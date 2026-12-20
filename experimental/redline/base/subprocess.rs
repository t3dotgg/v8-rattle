// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/subprocess.cc, experimental/redline/base/subprocess.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::imports::{
    __errno_location, close, environ, fcntl_2, kill, pipe2, posix_spawn, posix_spawn_file_actions_adddup2,
    posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy, posix_spawn_file_actions_init,
    posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags, posix_spawnattr_setpgroup,
    posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigemptyset, sigfillset, strerror, waitpid,
};
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorI8PtrAllocator, VectorStringAllocator};
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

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
    pub stdout_data: basic_string<i8>,
    pub stderr_data: basic_string<i8>,
    pub elapsed_us: usize,
    /// Why `started` is false.
    pub error: basic_string<i8>,
}

impl SubprocessResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).started = false;
        (*this).timed_out = false;
        (*this).exit_code = -1;
        (*this).signal = 0;
        <basic_string<i8>>::construct(&raw mut (*this).stdout_data);
        <basic_string<i8>>::construct(&raw mut (*this).stderr_data);
        (*this).elapsed_us = 0;
        <basic_string<i8>>::construct(&raw mut (*this).error);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).error);
        <basic_string<i8>>::destroy(&raw mut (*this).stderr_data);
        <basic_string<i8>>::destroy(&raw mut (*this).stdout_data);
    }
}

impl rt::Destroy for SubprocessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubprocessResult) { SubprocessResult::destroy(this) }
}

/// Reads from `fd` into `out` until EOF, keeping at most `limit` bytes.
/// Returns false on EOF or error (i.e. when the fd should be closed).
pub unsafe fn drain_fd(fd: i32, out: *mut basic_string<i8>, limit: usize) -> bool {
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = read(fd, buffer as *mut rt::c_void, size_of::<[i8; 65536]>());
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
        if <basic_string<i8>>::size(out) < limit {
            <basic_string<i8>>::append_with_n(
                out,
                buffer as *const i8,
                (n as usize).min(limit.wrapping_sub(<basic_string<i8>>::size(out))),
            );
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
    ret: *mut SubprocessResult,
    argv: *const VectorStringAllocator,
    timeout_ms: isize,
    extra_env: *const VectorStringAllocator,
    max_output_bytes: usize,
) {
    SubprocessResult::construct(ret);
    let _result = rt::guard(ret);
    if VectorStringAllocator::empty(argv) {
        <basic_string<i8>>::assign_str_2(&raw mut (*ret).error, c"empty argv".as_ptr());
        core::mem::forget(_result);
        return;
    }
    let mut out_pipe = rt::room!([i32; 2]);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(&raw mut out_pipe as *mut i32, 0o2000000) != 0 {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(t.p(), c"pipe failed: %s".as_ptr(), rt::va!(strerror(*__errno_location())));
            <basic_string<i8>>::assign_move(&raw mut (*ret).error, t.live());
        }
        core::mem::forget(_result);
        return;
    }
    if pipe2(&raw mut err_pipe as *mut i32, 0o2000000) != 0 {
        let saved_errno = *__errno_location();
        close(out_pipe[0]);
        close(out_pipe[1]);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(t.p(), c"pipe failed: %s".as_ptr(), rt::va!(strerror(saved_errno)));
            <basic_string<i8>>::assign_move(&raw mut (*ret).error, t.live());
        }
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(VectorI8PtrAllocator, c_argv = VectorI8PtrAllocator::new());
    VectorI8PtrAllocator::reserve(&raw mut c_argv, VectorStringAllocator::size(argv).wrapping_add(1));
    for arg in rt::each(VectorStringAllocator::begin_const(argv).__i, VectorStringAllocator::end_const(argv).__i) {
        VectorI8PtrAllocator::push_back_move_move(&raw mut c_argv, <basic_string<i8>>::c_str(arg) as *mut i8);
    }
    VectorI8PtrAllocator::push_back_move_move(&raw mut c_argv, std::ptr::null_mut::<i8>());
    rt::scoped!(VectorI8PtrAllocator, c_env = VectorI8PtrAllocator::new());
    let mut e = *environ.p();
    while !e.is_null() && !(*e).is_null() {
        VectorI8PtrAllocator::push_back(&raw mut c_env, *e);
        e = e.add(1);
    }
    for kv in
        rt::each(VectorStringAllocator::begin_const(extra_env).__i, VectorStringAllocator::end_const(extra_env).__i)
    {
        VectorI8PtrAllocator::push_back_move_move(&raw mut c_env, <basic_string<i8>>::c_str(kv) as *mut i8);
    }
    VectorI8PtrAllocator::push_back_move_move(&raw mut c_env, std::ptr::null_mut::<i8>());
    rt::local!(posix_spawn_file_actions_t, actions = posix_spawn_file_actions_init());
    posix_spawn_file_actions_addopen(actions, 0, c"/dev/null".as_ptr(), 0, 0);
    posix_spawn_file_actions_adddup2(actions, out_pipe[1], 1);
    posix_spawn_file_actions_adddup2(actions, err_pipe[1], 2);
    rt::local!(posix_spawnattr_t, attr = posix_spawnattr_init());
    rt::local!(__sigset_t, empty_set = sigemptyset());
    posix_spawnattr_setsigmask(attr, empty_set);
    rt::local!(__sigset_t, default_set = sigfillset());
    posix_spawnattr_setsigdefault(attr, default_set);
    // A new process group so that a timeout kill takes helper processes too.
    posix_spawnattr_setpgroup(attr, 0);
    posix_spawnattr_setflags(attr, 8 | 4 | 2);
    let mut pid: i32 = -1;
    let stopwatch = Stopwatch::new();
    let rc = posix_spawn(
        &raw mut pid,
        *VectorI8PtrAllocator::index(&raw mut c_argv, 0),
        actions,
        attr,
        VectorI8PtrAllocator::data(&raw mut c_argv),
        VectorI8PtrAllocator::data(&raw mut c_env),
    );
    posix_spawn_file_actions_destroy(actions);
    posix_spawnattr_destroy(attr);
    close(out_pipe[1]);
    close(err_pipe[1]);
    if rc != 0 {
        close(out_pipe[0]);
        close(err_pipe[0]);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"posix_spawn(%s) failed: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index_const(argv, 0)), strerror(rc)),
            );
            <basic_string<i8>>::assign_move(&raw mut (*ret).error, t.live());
        }
        core::mem::forget(_result);
        return;
    }
    // No core dumps from children (they may crash on purpose). Setting this on
    // the child pid avoids racing with other threads or suppressing core dumps
    // for redline itself.
    let no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
    prlimit(pid, RLIMIT_CORE, &raw const no_core, std::ptr::null_mut::<rlimit>());
    (*ret).started = true;
    set_non_blocking(out_pipe[0]);
    set_non_blocking(err_pipe[0]);
    let mut fds: [i32; 2] = [out_pipe[0], err_pipe[0]];
    let mut sinks: [*mut basic_string<i8>; 2] = [&raw mut (*ret).stdout_data, &raw mut (*ret).stderr_data];
    let mut open_count: i32 = 2;
    let mut killed = false;
    while open_count > 0 {
        let mut pfds = rt::room!([pollfd; 2]);
        let mut n: i32 = 0;
        for i in 0..2i32 {
            if *(&raw mut fds as *mut i32).offset(i as isize) >= 0 {
                *(&raw mut pfds as *mut pollfd).offset(n as isize) =
                    pollfd { fd: *(&raw mut fds as *mut i32).offset(i as isize), events: 1, revents: 0 };
                n = n.wrapping_add(1);
            }
        }
        let elapsed_ms = (Stopwatch::elapsed_us(&raw const stopwatch) / 1000) as isize;
        let wait_ms: i32 = if killed { 1000 } else { timeout_ms.wrapping_sub(elapsed_ms).max(0) as i32 };
        let ready = poll(&raw mut pfds as *mut pollfd, n as usize, wait_ms);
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
            (*ret).timed_out = true;
            killed = true;
            continue;
        }
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        while i < 2 {
            'next: {
                if *(&raw mut fds as *mut i32).offset(i as isize) < 0 {
                    break 'next;
                }
                let p = (&raw mut pfds as *mut pollfd).offset(j as isize) as *const pollfd;
                j = j.wrapping_add(1);
                if (*p).revents == 0 {
                    break 'next;
                }
                if !drain_fd(
                    *(&raw mut fds as *mut i32).offset(i as isize),
                    *(&raw mut sinks as *mut *mut basic_string<i8>).offset(i as isize),
                    max_output_bytes,
                ) {
                    close(*(&raw mut fds as *mut i32).offset(i as isize));
                    *(&raw mut fds as *mut i32).offset(i as isize) = -1;
                    open_count = open_count.wrapping_sub(1);
                }
            }
            i += 1;
        }
    }
    for i in 0..2i32 {
        if *(&raw mut fds as *mut i32).offset(i as isize) >= 0 {
            close(*(&raw mut fds as *mut i32).offset(i as isize));
        }
    }
    let mut status: i32 = 0;
    while waitpid(pid, &raw mut status, 0) < 0 {
        if *__errno_location() != 4 {
            break;
        }
    }
    (*ret).elapsed_us = Stopwatch::elapsed_us(&raw const stopwatch);
    if (status & 0x7f) == 0 {
        (*ret).exit_code = (status & 0xff00) >> 8;
    } else if ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
        (*ret).signal = status & 0x7f;
    }
    core::mem::forget(_result);
}
