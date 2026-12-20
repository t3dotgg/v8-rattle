// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/process_run.cc, experimental/redline/exec/process_run.h

use crate::experimental::redline::base::time_util::Stopwatch;
use crate::imports::{
    __errno_location, close, kill, pipe2, posix_spawn, posix_spawn_file_actions_adddup2,
    posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init,
    posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags, posix_spawnattr_setpgroup,
    posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigemptyset, sigfillset, strerror, waitpid,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::{add_str_string, string};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairString, vector};
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

// Runs a program once as a plain process (no REPRL): stdout goes to
// /dev/null, stderr is captured (bounded), and the process is killed after a
// timeout. The crash amplifier uses it to measure a d8 command line exactly as
// ClusterFuzz runs it.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessResult {
    /// false: the process could not be spawned
    pub started: bool,
    /// valid if signal == 0
    pub exit_code: i32,
    /// the signal that ended the process, or 0
    pub signal: i32,
    /// killed after the timeout
    pub timed_out: bool,
    pub wall_us: usize,
    /// at most max_stderr bytes
    pub stderr_text: string,
    /// why it could not be spawned
    pub error: string,
}

impl ProcessResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            started: false,
            exit_code: 0,
            signal: 0,
            timed_out: false,
            wall_us: 0,
            stderr_text: string::new(),
            error: string::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).error);
        string::destroy(&raw mut (*this).stderr_text);
    }
}

impl rt::Destroy for ProcessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProcessResult) { ProcessResult::destroy(this) }
}

/// `args` without argv[0]; `env` is the complete environment of the child.
pub unsafe fn run_process(
    ret: *mut ProcessResult,
    executable: *const string,
    args: *const vector<string, allocator<string>>,
    env: *const VectorStringPairString,
    timeout_us: usize,
    max_stderr: usize,
) {
    *ret = ProcessResult::new();
    let _result = rt::guard(ret);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(&raw mut err_pipe as *mut i32, 0o2000000) != 0 {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    *t.p() = string::with_s(c"pipe2: ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                strerror(*__errno_location()),
            );
            string::assign_move(&raw mut (*ret).error, t_2.live());
        }
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, argv_storage = vector::<string, allocator<string>>::new());
    vector::<string, allocator<string>>::reserve(
        &raw mut argv_storage,
        vector::<string, allocator<string>>::size(args).wrapping_add(1),
    );
    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut argv_storage, executable);
    vector::<string, allocator<string>>::insert_copy_with_last_string(
        &raw mut argv_storage,
        __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::end_mut(&raw mut argv_storage)),
        vector::<string, allocator<string>>::begin(args),
        vector::<string, allocator<string>>::end(args),
    );
    rt::scoped!(vector<*mut i8, allocator<*mut i8>>, argv = vector::<*mut i8, allocator<*mut i8>>::new());
    vector::<*mut i8, allocator<*mut i8>>::reserve(
        &raw mut argv,
        vector::<string, allocator<string>>::size(&raw const argv_storage).wrapping_add(1),
    );
    for s in rt::each(
        vector::<string, allocator<string>>::begin_mut(&raw mut argv_storage).__i,
        vector::<string, allocator<string>>::end_mut(&raw mut argv_storage).__i,
    ) {
        vector::<*mut i8, allocator<*mut i8>>::push_back_move(&raw mut argv, string::data_mut(s));
    }
    vector::<*mut i8, allocator<*mut i8>>::push_back_move(&raw mut argv, std::ptr::null_mut::<i8>());
    rt::scoped!(vector<string, allocator<string>>, env_storage = vector::<string, allocator<string>>::new());
    vector::<string, allocator<string>>::reserve(&raw mut env_storage, VectorStringPairString::size(env));
    let mut begin = VectorStringPairString::begin(env);
    let end = VectorStringPairString::end(env);
    while !eq_wrap_iter_wrap_iter::<pair<string, string>>(begin, end) {
        {
            let parts = begin.deref();
            let key = &raw const (*parts).first;
            let value = &raw const (*parts).second;
            rt::scoped!(string, entry = string::new_copy(key));
            string::add_assign_i8(&raw mut entry, b'=' as i8);
            string::add_assign(&raw mut entry, value);
            vector::<string, allocator<string>>::push_back(&raw mut env_storage, &raw mut entry);
        }
        __wrap_iter::<*const pair<string, string>>::inc(&raw mut begin);
    }
    rt::scoped!(vector<*mut i8, allocator<*mut i8>>, envp = vector::<*mut i8, allocator<*mut i8>>::new());
    vector::<*mut i8, allocator<*mut i8>>::reserve(
        &raw mut envp,
        vector::<string, allocator<string>>::size(&raw const env_storage).wrapping_add(1),
    );
    for s in rt::each(
        vector::<string, allocator<string>>::begin_mut(&raw mut env_storage).__i,
        vector::<string, allocator<string>>::end_mut(&raw mut env_storage).__i,
    ) {
        vector::<*mut i8, allocator<*mut i8>>::push_back_move(&raw mut envp, string::data_mut(s));
    }
    vector::<*mut i8, allocator<*mut i8>>::push_back_move(&raw mut envp, std::ptr::null_mut::<i8>());
    rt::local!(posix_spawn_file_actions_t, actions = posix_spawn_file_actions_init());
    posix_spawn_file_actions_addopen(actions, 0, c"/dev/null".as_ptr(), 0, 0);
    posix_spawn_file_actions_addopen(actions, 1, c"/dev/null".as_ptr(), 1, 0);
    posix_spawn_file_actions_adddup2(actions, err_pipe[1], 2);
    rt::local!(posix_spawnattr_t, attr = posix_spawnattr_init());
    rt::local!(__sigset_t, empty_set = sigemptyset());
    posix_spawnattr_setsigmask(attr, empty_set);
    rt::local!(__sigset_t, default_set = sigfillset());
    posix_spawnattr_setsigdefault(attr, default_set);
    posix_spawnattr_setpgroup(attr, 0);
    posix_spawnattr_setflags(attr, 8 | 4 | 2);
    let mut pid: i32 = 0;
    let clock = Stopwatch::new();
    let rc = posix_spawn(
        &raw mut pid,
        string::c_str(executable),
        actions,
        attr,
        vector::<*mut i8, allocator<*mut i8>>::data_mut(&raw mut argv),
        vector::<*mut i8, allocator<*mut i8>>::data_mut(&raw mut envp),
    );
    posix_spawn_file_actions_destroy(actions);
    posix_spawnattr_destroy(attr);
    close(err_pipe[1]);
    if rc != 0 {
        close(err_pipe[0]);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                t_2.p(),
                {
                    *t.p() = string::with_s(c"posix_spawn: ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                strerror(rc),
            );
            string::assign_move(&raw mut (*ret).error, t_2.live());
        }
        core::mem::forget(_result);
        return;
    }
    let no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
    prlimit(pid, RLIMIT_CORE, &raw const no_core, std::ptr::null_mut::<rlimit>());
    (*ret).started = true;
    // Read stderr until EOF or the timeout; keep at most max_stderr bytes.
    rt::local!(buffer, [i8; 8192]);
    let mut open = true;
    while open {
        let elapsed = Stopwatch::elapsed_us(&raw const clock);
        if elapsed >= timeout_us {
            (*ret).timed_out = true;
            kill(pid.wrapping_neg(), 9);
            kill(pid, 9);
            break;
        }
        let left_ms = timeout_us.wrapping_sub(elapsed).wrapping_add(999) / 1000;
        let mut pfd = pollfd { fd: err_pipe[0], events: 1, revents: 0 };
        let ready = poll(&raw mut pfd, 1, left_ms.min(1000) as i32);
        if ready < 0 && *__errno_location() != 4 {
            break;
        }
        if ready <= 0 {
            continue;
        }
        let n = read(err_pipe[0], buffer as *mut rt::c_void, rt::len(buffer));
        if n > 0 {
            let room = max_stderr.wrapping_sub(max_stderr.min(string::size(&raw const (*ret).stderr_text)));
            string::append_with_n(&raw mut (*ret).stderr_text, buffer as *const i8, room.min(n as usize));
        } else if n == 0 || *__errno_location() != 4 {
            open = false;
        }
    }
    close(err_pipe[0]);
    let mut status: i32 = 0;
    while waitpid(pid, &raw mut status, 0) < 0 && *__errno_location() == 4 {}
    (*ret).wall_us = Stopwatch::elapsed_us(&raw const clock);
    if ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
        (*ret).signal = status & 0x7f;
    } else if (status & 0x7f) == 0 {
        (*ret).exit_code = (status & 0xff00) >> 8;
    }
    core::mem::forget(_result);
}
