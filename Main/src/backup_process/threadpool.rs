use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::{self, JoinHandle};

use super::copy_thread::{InData, OutData};

/*
fn sample() {
    let mut threadpool = ThreadPool::new(4);

    for x in 0..10 {
        let in_data = InData { ... };
        threadpool.execute(Box::new(func), in_data);
    }

    threadpool.stop();

    while let Ok(out_data) = threadpool.output_channel.recv() {
        ...
    }
}
*/


type Job = Box<dyn FnOnce(InData)->OutData + Send>;

enum JobMessage {
    NewJob(Job, InData),
    WorkerDone(usize, OutData),
    Terminate,
}

struct Worker {
    id: usize,
    jobs_channel: Receiver<JobMessage>,
    event_channel: Sender<JobMessage>,
}

impl Worker {
    fn run(&mut self) {
        //println!("Worker {} started", self.id);

        loop {
            // wait for job, terminate thread if channel dropped
            let (job, in_data) = match self.jobs_channel.recv() {
                Ok(job_msg) => match job_msg {
                    JobMessage::NewJob(job, in_data) => (job, in_data),
                    _ => panic!("Threadpool: sent non job message on jobs channel"),
                },
                Err(_err) => {
                    //println!("Worker {} terminated", self.id);
                    break;
                },
            };

            // execute job
            let out_data = job(in_data);

            // signal job ended
            self.event_channel.send(JobMessage::WorkerDone(self.id, out_data)).unwrap();
        }
    }
}

struct Scheduler {
    jobs_queue: Vec<(Job, InData)>,
    jobs_channels: Vec<Sender<JobMessage>>,
    free_workers: Vec<bool>,
    event_channel: Receiver<JobMessage>,
    output_channel: Sender<(OutData, usize)>,
}

impl Scheduler {
    fn run(&mut self) {
        //println!("Scheduler started");

        let mut termination_flag = false;

        loop {
            // wait for messages
            match self.event_channel.recv().unwrap() {
                JobMessage::NewJob(job, in_data) => {
                    if termination_flag { panic!("Termination requested, cannot assign new jobs"); }

                    self.run_or_queue_job(job, in_data);
                },
                JobMessage::WorkerDone(id, out_data) => {
                    // send result externally
                    self.output_channel.send((out_data, id)).unwrap();
                    
                    // manage jobs
                    match self.jobs_queue.pop() { 
                        Some((job, in_data)) => {
                            self.jobs_channels[id].send(JobMessage::NewJob(job, in_data)).unwrap();
                        },
                        None => {
                            self.free_workers[id] = true;
                            if termination_flag && self.all_ended() { break; }
                        },
                    }
                },
                JobMessage::Terminate => {
                    //println!("Scheduler to be terminated");
                    if self.all_ended() { break; }
                    else { termination_flag = true; }
                },
            }
        }
        
        //println!("Scheduler terminated");
        // termination cause jobs_channels Senders to be dropped
    }

    fn run_or_queue_job(&mut self, job: Job, in_data: InData) {
        // search free worker to send job to
        let mut id_found: (usize, bool) = (0, false);
        for id in 0..self.free_workers.len() {
            if self.free_workers[id] {
                id_found = (id, true);
                break;
            }
        }

        if id_found.1 {     // if free worker, assing job to worker
            let _ = self.jobs_channels[id_found.0].send(JobMessage::NewJob(job, in_data));
            self.free_workers[id_found.0] = false;
        } else {            // if all busy, place job in queue
            self.jobs_queue.push((job, in_data));
        }
    }

    fn all_ended(&self) -> bool {
        if self.jobs_queue.len() == 0
            && self.free_workers.iter().all(|is_free| *is_free)
        { true } else { false }
    }
}

pub struct ThreadPool {
    scheduler: Option<JoinHandle<()>>,
    workers: Vec<Option<JoinHandle<()>>>,
    event_channel: Sender<JobMessage>,
    pub output_channel: Receiver<(OutData, usize)>,
}

impl ThreadPool {
    pub fn new(n_threads: usize) -> Self {
        let (ev_ch_tx, ev_ch_rx) = channel();
        let (out_ch_tx, out_ch_rx) = channel();
        let mut jobs_channels_in = Vec::new();
        let mut workers = Vec::new();

        // create the workers
        for i in 0..n_threads {
            let (tx, rx) = channel();
            let mut worker = Worker { id: i, jobs_channel: rx, event_channel: ev_ch_tx.clone() };
            let worker_thread = thread::spawn(move || worker.run());

            // save tx in vector to be passed to scheduler
            jobs_channels_in.push(tx);

            // move rx in worker, clone tx of event channel to workers
            workers.push(Some(worker_thread));
        }

        // move rx of event channel to scheduler
        let mut sched = Scheduler {
            jobs_queue: Vec::new(),
            jobs_channels: jobs_channels_in,
            free_workers: Vec::from_iter(std::iter::repeat(true).take(n_threads)),  // all free
            event_channel: ev_ch_rx,
            output_channel: out_ch_tx,
        };
        let sched_thread = thread::spawn(move || sched.run());

        let scheduler = Some(sched_thread);

        //println!("ThreadPool started");

        ThreadPool { scheduler, workers, event_channel: ev_ch_tx, output_channel: out_ch_rx }
    }

    pub fn execute(&self, job: Job, in_data: InData) {
        self.event_channel.send(JobMessage::NewJob(job, in_data)).unwrap();
    }

    pub fn teminate(&self) {
        self.event_channel.send(JobMessage::Terminate).unwrap();
    }

    pub fn stop(&mut self) {

        self.scheduler.take().unwrap().join().unwrap();
        // joining scheduler cause job_channels end to be dropped

        for worker in &mut self.workers {
            worker.take().unwrap().join().unwrap();
        }

        //println!("ThreadPool terminated");
    }
}