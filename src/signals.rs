use std::{io, sync::atomic::{AtomicBool, AtomicI32, Ordering}};

pub(crate) static CANCELLED: AtomicBool = AtomicBool::new(false);
static SIGNAL: AtomicI32 = AtomicI32::new(0);

#[cfg(target_os="macos")]
unsafe fn errno()->*mut libc::c_int { // SAFETY: this thread's errno accessor has no arguments or retained pointers.
    unsafe {libc::__error()}
}
#[cfg(target_os="linux")]
unsafe fn errno()->*mut libc::c_int { // SAFETY: this thread's errno accessor has no arguments or retained pointers.
    unsafe {libc::__errno_location()}
}
extern "C" fn graceful(signal:libc::c_int) {
    // SAFETY: errno is thread-local; the handler performs only lock-free atomic stores.
    unsafe {let pointer=errno();let saved=*pointer;let _=SIGNAL.compare_exchange(0,signal,Ordering::Relaxed,Ordering::Relaxed);CANCELLED.store(true,Ordering::Relaxed);*pointer=saved;}
}
extern "C" fn fatal(signal:libc::c_int) {
    // SAFETY: sigaction, sigemptyset, getpid and kill are async-signal-safe; all pointers refer to local C data.
    unsafe {let pointer=errno();let saved=*pointer;let mut action:libc::sigaction=std::mem::zeroed();libc::sigemptyset(&mut action.sa_mask);action.sa_sigaction=libc::SIG_DFL;libc::sigaction(signal,&action,std::ptr::null_mut());libc::kill(libc::getpid(),signal);*pointer=saved;}
}
fn reraise(signal:i32)->! {
    // SAFETY: restore default and unblock this signal after all workers have joined and temporary files dropped.
    unsafe {libc::signal(signal,libc::SIG_DFL);let mut set:libc::sigset_t=std::mem::zeroed();libc::sigemptyset(&mut set);libc::sigaddset(&mut set,signal);libc::sigprocmask(libc::SIG_UNBLOCK,&set,std::ptr::null_mut());libc::raise(signal);libc::_exit(128+signal);}
}
pub(crate) struct Signals {old:Vec<(i32,libc::sigaction)>,mask:libc::sigset_t}
impl Signals {
    pub(crate) fn install()->io::Result<Self> {
        // SAFETY: initialized C signal sets and actions are passed to checked OS calls, with no retained pointers.
        unsafe {
            let mut mask:libc::sigset_t=std::mem::zeroed();
            if libc::sigprocmask(libc::SIG_SETMASK,std::ptr::null(),&mut mask)<0 {return Err(io::Error::last_os_error());}
            let mut guard=Self {old:vec![],mask};let mut set:libc::sigset_t=std::mem::zeroed();libc::sigemptyset(&mut set);
            for signal in [libc::SIGINT,libc::SIGTERM,libc::SIGHUP,libc::SIGQUIT,libc::SIGABRT,libc::SIGILL,libc::SIGTRAP,libc::SIGSEGV,libc::SIGBUS,libc::SIGFPE] {
                let mut action:libc::sigaction=std::mem::zeroed();libc::sigemptyset(&mut action.sa_mask);
                let is_graceful=matches!(signal,libc::SIGINT|libc::SIGTERM|libc::SIGHUP|libc::SIGQUIT);
                action.sa_sigaction=if is_graceful {graceful as *const () as usize} else {fatal as *const () as usize};
                action.sa_flags=if is_graceful {0} else {libc::SA_RESETHAND};
                let mut old=std::mem::zeroed();if libc::sigaction(signal,&action,&mut old)<0 {return Err(io::Error::last_os_error());}
                guard.old.push((signal,old));libc::sigaddset(&mut set,signal);
            }
            if libc::sigprocmask(libc::SIG_UNBLOCK,&set,std::ptr::null_mut())<0 {return Err(io::Error::last_os_error());}
            Ok(guard)
        }
    }
}
impl Drop for Signals {
    fn drop(&mut self) { // SAFETY: saved actions and mask came from this process; all worker owners have ended.
        unsafe {for (signal,action) in &self.old {libc::sigaction(*signal,action,std::ptr::null_mut());}libc::sigprocmask(libc::SIG_SETMASK,&self.mask,std::ptr::null_mut());}
    }
}

pub(crate) fn reraise_if_cancelled() {
    let signal = SIGNAL.load(Ordering::Relaxed);
    if signal != 0 {
        reraise(signal);
    }
}
