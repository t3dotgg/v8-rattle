// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/process_run.cc, experimental/redline/exec/process_run.h

use std::ptr;
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::imports::{
    __errno_location, close, kill, pipe2, posix_spawn, posix_spawn_file_actions_adddup2,
    posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init,
    posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags, posix_spawnattr_setpgroup,
    posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigemptyset, sigfillset, strerror, waitpid,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::{add_string, string};
use crate::lib::vector::{VectorStringPairString, vector};
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) {
        self.error.destroy();
        self.stderr_text.destroy();
    }
}

impl rt::Destroy for ProcessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProcessResult) { ProcessResult::destroy(&*this) }
}

/// `args` without argv[0]; `env` is the complete environment of the child.
pub unsafe fn run_process(
    ret: Ptr<ProcessResult>,
    executable: Ptr<string>,
    args: Ptr<vector<string, allocator<string>>>,
    env: Ptr<VectorStringPairString>,
    timeout_us: usize,
    max_stderr: usize,
) {
    *ret.m() = ProcessResult::new();
    let _result = rt::guard(ret);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(err_pipe.p().raw() as *mut i32, 0o2000000) != 0 {
        {
            rt::scoped!(string, t = string::with_value(c"pipe2: ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_string(t.p(), Ptr::new(strerror(*__errno_location()))));
            ret.error.assign_move(t_2);
        }
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, argv_storage = vector::<string, allocator<string>>::new());
    argv_storage.reserve(args.size().wrapping_add(1));
    argv_storage.push_back_copy_3(executable);
    argv_storage.insert_copy_with_last_wrap_iter_ptr_2(
        __wrap_iter::from_ptr(argv_storage.end_mut()),
        args.begin(),
        args.end(),
    );
    rt::scoped!(vector<Ptr<i8>, allocator<Ptr<i8>>>, argv = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new());
    argv.reserve(argv_storage.size().wrapping_add(1));
    for s in rt::each(argv_storage.begin_mut().__i, argv_storage.end_mut().__i) {
        argv.push_back_move(s.data_mut());
    }
    argv.push_back_move(Ptr::null());
    rt::scoped!(vector<string, allocator<string>>, env_storage = vector::<string, allocator<string>>::new());
    env_storage.reserve(env.size());
    let begin = env.begin();
    let end = env.end();
    while !eq_wrap_iter(begin, end) {
        {
            let parts = begin.deref();
            let key = parts.first.p();
            let value = parts.second.p();
            rt::scoped!(string, entry = string::new_copy(key));
            entry.add_assign_i8(b'=' as i8);
            entry.add_assign(value);
            env_storage.push_back(entry.p());
        }
        begin.inc();
    }
    rt::scoped!(vector<Ptr<i8>, allocator<Ptr<i8>>>, envp = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new());
    envp.reserve(env_storage.size().wrapping_add(1));
    for s in rt::each(env_storage.begin_mut().__i, env_storage.end_mut().__i) {
        envp.push_back_move(s.data_mut());
    }
    envp.push_back_move(Ptr::null());
    rt::local!(actions, posix_spawn_file_actions_t);
    posix_spawn_file_actions_init(actions.raw());
    posix_spawn_file_actions_addopen(actions.raw(), 0, c"/dev/null".as_ptr(), 0, 0);
    posix_spawn_file_actions_addopen(actions.raw(), 1, c"/dev/null".as_ptr(), 1, 0);
    posix_spawn_file_actions_adddup2(actions.raw(), err_pipe[1], 2);
    rt::local!(attr, posix_spawnattr_t);
    posix_spawnattr_init(attr.raw());
    rt::local!(empty_set, __sigset_t);
    sigemptyset(empty_set.raw());
    posix_spawnattr_setsigmask(attr.raw(), empty_set.raw());
    rt::local!(default_set, __sigset_t);
    sigfillset(default_set.raw());
    posix_spawnattr_setsigdefault(attr.raw(), default_set.raw());
    posix_spawnattr_setpgroup(attr.raw(), 0);
    posix_spawnattr_setflags(attr.raw(), 8 | 4 | 2);
    let mut pid: i32 = 0;
    let clock = Stopwatch::new();
    let rc = posix_spawn(
        pid.p().raw(),
        executable.c_str().raw(),
        actions.raw(),
        attr.raw(),
        argv.data_mut().raw(),
        envp.data_mut().raw(),
    );
    posix_spawn_file_actions_destroy(actions.raw());
    posix_spawnattr_destroy(attr.raw());
    close(err_pipe[1]);
    if rc != 0 {
        close(err_pipe[0]);
        {
            rt::scoped!(string, t = string::with_value(c"posix_spawn: ".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_string(t.p(), Ptr::new(strerror(rc))));
            ret.error.assign_move(t_2);
        }
        core::mem::forget(_result);
        return;
    }
    let mut no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
    prlimit(pid, RLIMIT_CORE, no_core.p().raw(), ptr::null_mut());
    ret.m().started = true;
    // Read stderr until EOF or the timeout; keep at most max_stderr bytes.
    rt::local!(buffer, [i8; 8192]);
    let mut open = true;
    while open {
        let elapsed = clock.elapsed_us();
        if elapsed >= timeout_us {
            ret.m().timed_out = true;
            kill(pid.wrapping_neg(), 9);
            kill(pid, 9);
            break;
        }
        let left_ms = timeout_us.wrapping_sub(elapsed).wrapping_add(999) / 1000;
        let mut pfd = pollfd { fd: err_pipe[0], events: 1, revents: 0 };
        let ready = poll(pfd.p().raw(), 1, left_ms.min(1000) as i32);
        if ready < 0 && *__errno_location() != 4 {
            break;
        }
        if ready <= 0 {
            continue;
        }
        let n = read(err_pipe[0], buffer.raw() as *mut rt::c_void, rt::len(buffer));
        if n > 0 {
            let room = max_stderr.wrapping_sub(max_stderr.min(ret.stderr_text.size()));
            ret.stderr_text.append_with_n(buffer.cast(), room.min(n as usize));
        } else if n == 0 || *__errno_location() != 4 {
            open = false;
        }
    }
    close(err_pipe[0]);
    let mut status: i32 = 0;
    while waitpid(pid, status.p().raw(), 0) < 0 && *__errno_location() == 4 {}
    ret.m().wall_us = clock.elapsed_us();
    if ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
        ret.m().signal = status & 0x7f;
    } else if (status & 0x7f) == 0 {
        ret.m().exit_code = (status & 0xff00) >> 8;
    }
    core::mem::forget(_result);
}
