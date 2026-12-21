// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/subprocess.cc, experimental/redline/base/subprocess.h

use std::ptr;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::imports::{
    __errno_location, close, environ, fcntl_2, kill, pipe2, posix_spawn, posix_spawn_file_actions_adddup2,
    posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init,
    posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags, posix_spawnattr_setpgroup,
    posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigemptyset, sigfillset, strerror, waitpid,
};
use crate::lib::memory::allocator;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use rt::{Place as _, Ptr, Text as _};

/// Result of running a child process to completion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubprocessResult {
    /// True if the child was started at all.
    pub started: bool,
    /// True if the child was killed because it exceeded the timeout.
    pub timed_out: bool,
    /// Exit code if the child exited normally, otherwise -1.
    pub exit_code: i32,
    /// Terminating signal if the child was killed by one, otherwise 0.
    pub signal: i32,
    pub stdout_data: string,
    pub stderr_data: string,
    pub elapsed_us: usize,
    /// Why `started` is false.
    pub error: string,
}

impl SubprocessResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            started: false,
            timed_out: false,
            exit_code: -1,
            signal: 0,
            stdout_data: string::new(),
            stderr_data: string::new(),
            elapsed_us: 0,
            error: string::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.error.destroy();
        self.stderr_data.destroy();
        self.stdout_data.destroy();
    }
}

impl rt::Destroy for SubprocessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubprocessResult) { SubprocessResult::destroy(&*this) }
}

/// Reads from `fd` into `out` until EOF, keeping at most `limit` bytes.
/// Returns false on EOF or error (i.e. when the fd should be closed).
pub unsafe fn drain_fd(fd: i32, out: Ptr<string>, limit: usize) -> bool {
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = read(fd, buffer.raw() as *mut rt::c_void, rt::len(buffer));
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            // keep open only if it would block
            return *__errno_location() == 11;
        }
        if n == 0 {
            return false;
        }
        if out.size() < limit {
            out.append_with_n(buffer.cast(), (n as usize).min(limit.wrapping_sub(out.size())));
        }
    }
}

pub unsafe fn set_non_blocking(fd: i32) {
    let flags = fcntl_2(fd, 3, 0);
    if flags >= 0 {
        fcntl_2(fd, 4, flags | 0o4000);
    }
}

/// Runs `argv` (argv[0] is the executable path) with stdin from /dev/null,
/// capturing stdout and stderr (each truncated at `max_output_bytes`). Kills
/// the process group after `timeout_ms` milliseconds. Core dumps are disabled.
/// The child's environment is inherited; `extra_env` (KEY=VALUE) is appended.
pub unsafe fn run_subprocess(
    ret: Ptr<SubprocessResult>,
    argv: Ptr<vector<string, allocator<string>>>,
    timeout_ms: isize,
    extra_env: Ptr<vector<string, allocator<string>>>,
    max_output_bytes: usize,
) {
    *ret.m() = SubprocessResult::new();
    let _result = rt::guard(ret);
    if argv.empty() {
        ret.error.assign_str_2(c"empty argv".p());
        core::mem::forget(_result);
        return;
    }
    let mut out_pipe = rt::room!([i32; 2]);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(out_pipe.p().raw() as *mut i32, 0o2000000) != 0 {
        {
            rt::object!(
                string,
                t = string_printf(c"pipe failed: %s".p(), rt::va!(Ptr::new(strerror(*__errno_location()))))
            );
            ret.error.assign_move(t);
        }
        core::mem::forget(_result);
        return;
    }
    if pipe2(err_pipe.p().raw() as *mut i32, 0o2000000) != 0 {
        let saved_errno = *__errno_location();
        close(out_pipe[0]);
        close(out_pipe[1]);
        {
            rt::object!(string, t = string_printf(c"pipe failed: %s".p(), rt::va!(Ptr::new(strerror(saved_errno)))));
            ret.error.assign_move(t);
        }
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(vector<Ptr<i8>, allocator<Ptr<i8>>>, c_argv = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new());
    c_argv.reserve(argv.size().wrapping_add(1));
    for arg in rt::each(argv.begin().__i, argv.end().__i) {
        c_argv.push_back_move(arg.c_str());
    }
    c_argv.push_back_move(Ptr::null());
    rt::scoped!(vector<Ptr<i8>, allocator<Ptr<i8>>>, c_env = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new());
    let mut e = *environ.p();
    while !e.is_null() && !(*e).is_null() {
        c_env.push_back_copy(*e);
        e = e.add(1);
    }
    for kv in rt::each(extra_env.begin().__i, extra_env.end().__i) {
        c_env.push_back_move(kv.c_str());
    }
    c_env.push_back_move(Ptr::null());
    rt::local!(actions, posix_spawn_file_actions_t);
    posix_spawn_file_actions_init(actions.raw());
    posix_spawn_file_actions_addopen(actions.raw(), 0, c"/dev/null".as_ptr(), 0, 0);
    posix_spawn_file_actions_adddup2(actions.raw(), out_pipe[1], 1);
    posix_spawn_file_actions_adddup2(actions.raw(), err_pipe[1], 2);
    rt::local!(attr, posix_spawnattr_t);
    posix_spawnattr_init(attr.raw());
    rt::local!(empty_set, __sigset_t);
    sigemptyset(empty_set.raw());
    posix_spawnattr_setsigmask(attr.raw(), empty_set.raw());
    rt::local!(default_set, __sigset_t);
    sigfillset(default_set.raw());
    posix_spawnattr_setsigdefault(attr.raw(), default_set.raw());
    // A new process group so that a timeout kill takes helper processes too.
    posix_spawnattr_setpgroup(attr.raw(), 0);
    posix_spawnattr_setflags(attr.raw(), 8 | 4 | 2);
    let mut pid: i32 = -1;
    let stopwatch = Stopwatch::new();
    let rc = posix_spawn(
        pid.p().raw(),
        (*c_argv.index_mut(0)).raw(),
        actions.raw(),
        attr.raw(),
        c_argv.data_mut().raw(),
        c_env.data_mut().raw(),
    );
    posix_spawn_file_actions_destroy(actions.raw());
    posix_spawnattr_destroy(attr.raw());
    close(out_pipe[1]);
    close(err_pipe[1]);
    if rc != 0 {
        close(out_pipe[0]);
        close(err_pipe[0]);
        {
            rt::object!(
                string,
                t = string_printf(
                    c"posix_spawn(%s) failed: %s".p(),
                    rt::va!(argv.index(0).c_str(), Ptr::new(strerror(rc)))
                )
            );
            ret.error.assign_move(t);
        }
        core::mem::forget(_result);
        return;
    }
    // No core dumps from children (they may crash on purpose). Setting this on
    // the child pid avoids racing with other threads or suppressing core dumps
    // for redline itself.
    let mut no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
    prlimit(pid, RLIMIT_CORE, no_core.p().raw(), ptr::null_mut());
    ret.m().started = true;
    set_non_blocking(out_pipe[0]);
    set_non_blocking(err_pipe[0]);
    let mut fds: [i32; 2] = [out_pipe[0], err_pipe[0]];
    let mut sinks: [Ptr<string>; 2] = [ret.stdout_data.p(), ret.stderr_data.p()];
    let mut open_count: i32 = 2;
    let mut killed = false;
    while open_count > 0 {
        let mut pfds = rt::room!([pollfd; 2]);
        let mut n: i32 = 0;
        for i in 0..2i32 {
            if *fds.p().cast::<i32>().offset(i as isize) >= 0 {
                *pfds.p().cast::<pollfd>().offset(n as isize).m() =
                    pollfd { fd: *fds.p().cast::<i32>().offset(i as isize), events: 1, revents: 0 };
                n = n.wrapping_add(1);
            }
        }
        let elapsed_ms = (stopwatch.elapsed_us() / 1000) as isize;
        let wait_ms: i32 = if killed { 1000 } else { timeout_ms.wrapping_sub(elapsed_ms).max(0) as i32 };
        let ready = poll(pfds.p().raw() as *mut pollfd, n as usize, wait_ms);
        if ready < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            break;
        }
        if ready == 0 {
            if killed {
                // give up waiting for output after a kill
                break;
            }
            // Timeout: kill the whole process group.
            kill(pid.wrapping_neg(), 9);
            kill(pid, 9);
            ret.m().timed_out = true;
            killed = true;
            continue;
        }
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        while i < 2 {
            'next: {
                if *fds.p().cast::<i32>().offset(i as isize) < 0 {
                    break 'next;
                }
                let p = pfds.p().cast::<pollfd>().offset(j as isize);
                j = j.wrapping_add(1);
                if p.revents == 0 {
                    break 'next;
                }
                if !drain_fd(
                    *fds.p().cast::<i32>().offset(i as isize),
                    *sinks.p().cast::<Ptr<string>>().offset(i as isize),
                    max_output_bytes,
                ) {
                    close(*fds.p().cast::<i32>().offset(i as isize));
                    *fds.p().cast::<i32>().offset(i as isize).m() = -1;
                    open_count = open_count.wrapping_sub(1);
                }
            }
            i += 1;
        }
    }
    for i in 0..2i32 {
        if *fds.p().cast::<i32>().offset(i as isize) >= 0 {
            close(*fds.p().cast::<i32>().offset(i as isize));
        }
    }
    let mut status: i32 = 0;
    while waitpid(pid, status.p().raw(), 0) < 0 {
        if *__errno_location() != 4 {
            break;
        }
    }
    ret.m().elapsed_us = stopwatch.elapsed_us();
    if (status & 0x7f) == 0 {
        ret.m().exit_code = (status & 0xff00) >> 8;
    } else if ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
        ret.m().signal = status & 0x7f;
    }
    core::mem::forget(_result);
}
