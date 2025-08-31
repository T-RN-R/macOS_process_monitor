use std::{borrow::Cow, thread, time};

use endpoint_sec::{sys::es_event_type_t, version, Client, Event, Message, Process, Thread};
/* 
To disable System Integrity Protection (SIP) on macOS, restart your Mac into Recovery mode by holding the power button
during startup. From there, open Terminal from the Utilities menu, type `csrutil disable`, 
and press Enter. After confirming and restarting your Mac, SIP will be disabled. 

build:
make && sign.sh
run:
sudo target/release/process_monitor
 */
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Inform the crate of the runtime macOS version
    version::set_runtime_version(15,6,0);

    // Create client with a handler that logs exec (process start) events
    let mut client = Client::new(|_arg1, message: Message| {
        if let Some(exec) = message.event() {
            let process = message.process();
            let Some(thread) = message.thread() else {
                println!("No thread");
                return;
            };
            let Some(seq_num) = message.seq_num() else {
                println!("No seq_num");
                return;
            };
            process_event(seq_num, process, thread, exec);
        }
    })?;

    // Subscribe to exec notification events (process starts)
    client.subscribe(&[es_event_type_t::ES_EVENT_TYPE_NOTIFY_EXEC, es_event_type_t::ES_EVENT_TYPE_NOTIFY_MMAP, es_event_type_t::ES_EVENT_TYPE_NOTIFY_MPROTECT])?;

    // Start receiving events (blocks)
    thread::sleep(time::Duration::from_secs(10));

    Ok(())
}


fn process_event(seq_num: u64, process: Process, thread: Thread, event: Event) {
    let caller = process.executable().path().to_str().unwrap_or_else(|| "<unknown>");
    let thread_id = thread.thread_id();
    match event{
        Event::NotifyExec(exec) => {
            let process = exec.target();
            let args = exec.args().map(|arg| arg.to_string_lossy()).collect::<Vec<Cow<'_, str>>>().join(" ");
            let executable = process.executable().path().to_str().unwrap_or_else(|| "<unknown>");
            let ppid = process.ppid();
            let session_id = process.session_id();
            println!("({seq_num}): ProcessStart: thread_id={} caller={} executable={} args={} ppid={} session_id={}", thread_id, caller, executable, args, ppid, session_id);
        },
        Event::NotifyMmap(mmap) => {
            let protection = mmap.protection();
            if (protection |0x3 ) != protection {
                return;
            }
            let source = mmap.source().path().to_str().unwrap_or_else(|| "<unknown>");
            println!("({seq_num}): Mmap: thread_id={} caller={} protection={:x} source={}", thread_id, caller, protection, source);
        }
        Event::NotifyMprotect(mprotect) => {
            let protection = mprotect.protection();
            // if PROT_EXEC is not set, return
            if (protection |0x3 ) != protection {
                return;
            }
            let address = mprotect.address();
            println!("({seq_num}): Mprotect: thread_id={} caller={} protection={:x} address={:x}", thread_id, caller, protection, address);
        }
        _ => {
            println!("({seq_num}): unknown event: {:?}", event);
        }
    }

}