use crate::{
    Lexicon, Query, QueryId, Suggestions, MAX_LEXICON_BYTES, PACK_REVISION, SEED_REVISION, SEED_TSV,
};
use std::{
    fs::File,
    io::{self, Read},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread::{self, JoinHandle},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Submit {
    Queued,
    /// The worker briefly owns the mailbox. No wait; caller may retry once.
    /// The attempted new revision still invalidates any previous result.
    Busy,
    DifferentLexicon,
    Closed,
}

struct Job {
    serial: u64,
    query: Query,
}

#[derive(Default)]
struct Mailbox {
    pending: Option<Job>,
    ready: Option<(u64, Suggestions)>,
}

#[derive(Default)]
struct Shared {
    mailbox: Mutex<Mailbox>,
    newest: AtomicU64,
    closed: AtomicBool,
}

impl Shared {
    fn current(&self, serial: u64) -> bool {
        !self.closed.load(Ordering::Acquire) && self.newest.load(Ordering::Acquire) == serial
    }
}

struct ExitFlag<'a>(&'a Shared);

impl Drop for ExitFlag<'_> {
    fn drop(&mut self) {
        self.0.closed.store(true, Ordering::Release);
        if let Ok(mut slot) = self.0.mailbox.lock() {
            slot.pending = None;
            slot.ready = None;
        }
    }
}

/// One background thread, one replaceable pending request, one consumable
/// result. A queued or computed old request cannot replace the current one.
/// The owner-side methods never wait for a lookup, lock, or thread exit.
///
/// The controller must still recheck the current query ID, focus, and mark
/// before accepting a result into UI. There is deliberately no editing API.
pub struct SuggestionWorker {
    revision: u64,
    serial: u64,
    shared: Arc<Shared>,
    thread: JoinHandle<()>,
}

impl SuggestionWorker {
    pub fn start(index: Lexicon) -> io::Result<Self> {
        Self::spawn(index.revision(), move || Some(Arc::new(index)), |_| {})
    }

    /// Build the dev-only seed index on the same background thread that
    /// searches it. A missing/bad index leaves normal typing unaffected.
    pub fn start_seed() -> io::Result<Self> {
        Self::spawn(
            SEED_REVISION,
            || {
                Lexicon::from_tsv(SEED_REVISION, SEED_TSV)
                    .ok()
                    .map(Arc::new)
            },
            |_| {},
        )
    }

    /// The path is caller-supplied by the app bundle. Only the worker opens,
    /// bounds, decodes and indexes it; missing or invalid data uses the seed.
    pub fn start_pack(path: PathBuf) -> io::Result<Self> {
        Self::spawn(PACK_REVISION, move || load_pack(path).map(Arc::new), |_| {})
    }

    /// The Linux adapter embeds the approved release data. Index construction
    /// occurs only on a worker and the immutable result is shared by all
    /// input contexts in the same engine process.
    pub fn start_embedded() -> io::Result<Self> {
        static INDEX: OnceLock<Option<Arc<Lexicon>>> = OnceLock::new();
        const PACK: &str = include_str!("../../../data/bn/borno-bn-v1.tsv");
        Self::spawn(
            PACK_REVISION,
            || INDEX.get_or_init(|| index_pack(PACK).map(Arc::new)).clone(),
            |_| {},
        )
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    fn spawn(
        revision: u64,
        load: impl FnOnce() -> Option<Arc<Lexicon>> + Send + 'static,
        before_lookup: impl Fn(QueryId) + Send + 'static,
    ) -> io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let background = Arc::clone(&shared);
        let thread = thread::Builder::new()
            .name("borno-suggestions".into())
            .stack_size(256 * 1024)
            .spawn(move || {
                let _exit = ExitFlag(&background);
                if let Some(index) = load().filter(|index| index.revision() == revision) {
                    run(&background, &index, before_lookup);
                }
            })?;
        Ok(Self {
            revision,
            serial: 0,
            shared,
            thread,
        })
    }

    pub fn try_submit(&mut self, query: Query) -> Submit {
        let Some(serial) = self.advance() else {
            return Submit::Closed;
        };
        if query.id().lexicon != self.revision {
            return Submit::DifferentLexicon;
        }
        let Ok(mut slot) = self.shared.mailbox.try_lock() else {
            return Submit::Busy;
        };
        if self.is_closed() {
            return Submit::Closed;
        }
        let replaced = slot.pending.replace(Job { serial, query });
        let stale_result = slot.ready.take();
        // Release the main-thread slot before allocation destructors or wake.
        drop(slot);
        drop((replaced, stale_result));
        self.thread.thread().unpark();
        Submit::Queued
    }

    /// Stop publishing a pending or already-computed snapshot without a wait.
    pub fn invalidate(&mut self) {
        self.advance();
        if let Ok(mut slot) = self.shared.mailbox.try_lock() {
            // Eagerly drop private snapshots when possible. If this contends
            // with a worker, the generation prevents delivery regardless.
            slot.pending = None;
            slot.ready = None;
        }
    }

    pub fn try_take(&mut self) -> Option<Suggestions> {
        let (serial, result) = self.shared.mailbox.try_lock().ok()?.ready.take()?;
        self.shared.current(serial).then_some(result)
    }

    pub fn is_closed(&self) -> bool {
        self.shared.closed.load(Ordering::Acquire)
    }

    fn advance(&mut self) -> Option<u64> {
        if self.is_closed() {
            return None;
        }
        let Some(next) = self.serial.checked_add(1) else {
            self.signal_exit();
            return None;
        };
        self.serial = next;
        self.shared.newest.store(next, Ordering::Release);
        Some(next)
    }

    fn signal_exit(&self) {
        self.shared.closed.store(true, Ordering::Release);
        self.thread.thread().unpark();
    }
}

impl Drop for SuggestionWorker {
    fn drop(&mut self) {
        self.signal_exit();
        // The handle detaches. No join, disk access, or notification callback.
    }
}

fn load_pack(path: PathBuf) -> Option<Lexicon> {
    let budget = MAX_LEXICON_BYTES - SEED_TSV.len() - 1;
    let mut data = String::new();
    let loaded = File::open(path).and_then(|file| {
        // Bundled regular files only; bound streaming reads even if metadata
        // changes. No arbitrary user-supplied resource search or network.
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not a regular pack",
            ));
        }
        file.take((budget + 1) as u64).read_to_string(&mut data)
    });
    if loaded.is_ok() && data.len() <= budget {
        index_pack(&data)
    } else {
        index_pack("")
    }
}

fn index_pack(pack: &str) -> Option<Lexicon> {
    if pack.len() < MAX_LEXICON_BYTES - SEED_TSV.len() {
        let mut data = String::with_capacity(pack.len() + SEED_TSV.len() + 1);
        data.push_str(pack);
        data.push('\n');
        data.push_str(SEED_TSV);
        if let Ok(index) = Lexicon::from_tsv_with_written(PACK_REVISION, &data) {
            return Some(index);
        }
    }
    Lexicon::from_tsv_with_written(PACK_REVISION, SEED_TSV).ok()
}

fn run(shared: &Shared, index: &Lexicon, before_lookup: impl Fn(QueryId)) {
    while !shared.closed.load(Ordering::Acquire) {
        let job = match shared.mailbox.lock() {
            Ok(mut slot) => slot.pending.take(),
            Err(_) => return,
        };
        let Some(Job { serial, query }) = job else {
            // An unpark sent before this park is retained as a token.
            thread::park();
            continue;
        };
        if !shared.current(serial) {
            continue;
        }
        before_lookup(query.id());
        if let Some(result) = index.suggest_while(&query, || shared.current(serial)) {
            let Ok(mut slot) = shared.mailbox.lock() else {
                return;
            };
            if shared.current(serial) {
                slot.ready = Some((serial, result));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MatchKind, QueryGate};
    use borno_core::{Event, Operation, Profile, Session};
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };

    const DEADLINE: Duration = Duration::from_secs(5);

    fn stamp(revision: u64) -> QueryId {
        QueryId {
            session: 1,
            activation: 1,
            composition: revision,
            lexicon: 7,
            settings: 1,
        }
    }

    fn query(revision: u64) -> Query {
        Query::new(stamp(revision), "ka", "ক").unwrap()
    }

    fn submit(worker: &mut SuggestionWorker, revision: u64) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            match worker.try_submit(query(revision)) {
                Submit::Queued => return,
                Submit::Busy if Instant::now() < deadline => thread::yield_now(),
                status => panic!("test failed to submit: {status:?}"),
            }
        }
    }

    fn wait(worker: &mut SuggestionWorker) -> Suggestions {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Some(result) = worker.try_take() {
                return result;
            }
            assert!(Instant::now() < deadline, "test worker timed out");
            thread::sleep(Duration::from_micros(100));
        }
    }

    #[test]
    fn a_slow_old_query_and_all_queued_intermediates_are_discarded() {
        let (observed, events) = mpsc::channel();
        let (release, block) = mpsc::sync_channel(1);
        let mut worker = SuggestionWorker::spawn(
            7,
            || Some(Arc::new(Lexicon::from_tsv(7, "ka\tকাল\t30").unwrap())),
            move |id| {
                observed.send(id).unwrap();
                if id.composition == 1 {
                    block.recv_timeout(DEADLINE).unwrap();
                }
            },
        )
        .unwrap();

        submit(&mut worker, 1);
        assert_eq!(events.recv_timeout(DEADLINE).unwrap(), stamp(1));
        for n in 2..=501 {
            submit(&mut worker, n);
        }
        assert!(worker.try_take().is_none());
        release.send(()).unwrap();
        let out = wait(&mut worker);
        assert_eq!(out.id(), stamp(501));
        assert_eq!(out.options()[1].kind, MatchKind::ExactReading);
        assert_eq!(events.recv_timeout(DEADLINE).unwrap(), stamp(501));
        assert!(events.try_recv().is_err());
    }

    #[test]
    fn invalidate_drops_already_completed_result_and_busy_never_waits() {
        let index = Lexicon::from_tsv(7, "ka\tকাল\t30").unwrap();
        let mut worker = SuggestionWorker::start(index).unwrap();
        submit(&mut worker, 1);
        let deadline = Instant::now() + DEADLINE;
        loop {
            if worker.shared.mailbox.lock().unwrap().ready.is_some() {
                break;
            }
            assert!(Instant::now() < deadline, "test worker timed out");
            thread::yield_now();
        }
        let shared = Arc::clone(&worker.shared);
        let held = shared.mailbox.lock().unwrap();
        assert_eq!(worker.try_submit(query(2)), Submit::Busy);
        assert!(worker.try_take().is_none());
        worker.invalidate();
        drop(held);
        assert!(worker.try_take().is_none());
        submit(&mut worker, 3);
        assert_eq!(wait(&mut worker).id(), stamp(3));
    }

    #[test]
    fn committed_word_and_new_focus_cannot_receive_slow_result() {
        let (observed, events) = mpsc::channel();
        let (release, block) = mpsc::sync_channel(1);
        let mut worker = SuggestionWorker::spawn(
            7,
            || Some(Arc::new(Lexicon::from_tsv(7, "ka\tকাল\t30").unwrap())),
            move |id| {
                observed.send(id).unwrap();
                if id.session == 1 {
                    block.recv_timeout(DEADLINE).unwrap();
                }
            },
        )
        .unwrap();
        let mut gate = QueryGate::default();
        gate.expect(stamp(1));
        submit(&mut worker, 1);
        assert_eq!(events.recv_timeout(DEADLINE).unwrap(), stamp(1));
        // The worker is still stalled on the first request. The real reducer
        // types and commits without a candidate response or a worker lock.
        let mut session = Session::new(Profile::Borno);
        assert_eq!(session.step(Event::Text("k")).text, "ক");
        assert_eq!(session.step(Event::Text("a")).text, "কা");
        let committed = session.step(Event::Text(" "));
        assert_eq!(committed.operation, Operation::Insert);
        assert_eq!(committed.text, "কা ");
        worker.invalidate();
        gate.invalidate();
        let new = QueryId {
            session: 2,
            activation: 2,
            ..stamp(1)
        };
        gate.expect(new);
        assert_eq!(
            worker.try_submit(Query::new(new, "ka", "কা").unwrap()),
            Submit::Queued
        );
        release.send(()).unwrap();
        let out = wait(&mut worker);
        assert!(gate.accepts(&out));
        assert_eq!(out.id(), new);
        assert_eq!(&*out.options()[0].text, "কা");
        assert_eq!(events.recv_timeout(DEADLINE).unwrap(), new);
    }

    #[test]
    fn unavailable_data_does_not_create_a_result() {
        let mut worker = SuggestionWorker::spawn(7, || None, |_| {}).unwrap();
        let deadline = Instant::now() + DEADLINE;
        while !worker.is_closed() {
            assert!(Instant::now() < deadline, "test worker failed to close");
            thread::yield_now();
        }
        assert_eq!(worker.try_submit(query(1)), Submit::Closed);
        assert!(worker.try_take().is_none());
    }
}
