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
use crate::lib::string::{add_move_str, basic_string};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{VectorI8PtrAllocator, VectorStringAllocator, VectorStringPairAllocatorString};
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
    pub stderr_text: basic_string<i8>,
    /// why it could not be spawned
    pub error: basic_string<i8>,
}

impl ProcessResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).started = false;
        (*this).exit_code = 0;
        (*this).signal = 0;
        (*this).timed_out = false;
        (*this).wall_us = 0;
        <basic_string<i8>>::construct(&raw mut (*this).stderr_text);
        <basic_string<i8>>::construct(&raw mut (*this).error);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).error);
        <basic_string<i8>>::destroy(&raw mut (*this).stderr_text);
    }
}

impl rt::Destroy for ProcessResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProcessResult) { ProcessResult::destroy(this) }
}

/// `args` without argv[0]; `env` is the complete environment of the child.
pub unsafe fn run_process(
    ret: *mut ProcessResult,
    executable: *const basic_string<i8>,
    args: *const VectorStringAllocator,
    env: *const VectorStringPairAllocatorString,
    timeout_us: usize,
    max_stderr: usize,
) {
    ProcessResult::construct(ret);
    let _result = rt::guard(ret);
    let mut err_pipe = rt::room!([i32; 2]);
    if pipe2(&raw mut err_pipe as *mut i32, 0o2000000) != 0 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"pipe2: ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                strerror(*__errno_location()),
            );
            <basic_string<i8>>::assign_move(&raw mut (*ret).error, t_2.live());
        }
        core::mem::forget(_result);
        return;
    }
    rt::scoped!(VectorStringAllocator, argv_storage = VectorStringAllocator::new());
    VectorStringAllocator::reserve(&raw mut argv_storage, VectorStringAllocator::size(args).wrapping_add(1));
    VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv_storage, executable);
    VectorStringAllocator::insert_with_last_string_ptr___wrap_iter(
        &raw mut argv_storage,
        __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(&raw mut argv_storage)),
        VectorStringAllocator::begin_const(args),
        VectorStringAllocator::end_const(args),
    );
    rt::scoped!(VectorI8PtrAllocator, argv = VectorI8PtrAllocator::new());
    VectorI8PtrAllocator::reserve(&raw mut argv, VectorStringAllocator::size(&raw const argv_storage).wrapping_add(1));
    for s in rt::each(
        VectorStringAllocator::begin(&raw mut argv_storage).__i,
        VectorStringAllocator::end(&raw mut argv_storage).__i,
    ) {
        VectorI8PtrAllocator::push_back_move_move(&raw mut argv, <basic_string<i8>>::data_mut(s));
    }
    VectorI8PtrAllocator::push_back_move_move(&raw mut argv, std::ptr::null_mut::<i8>());
    rt::scoped!(VectorStringAllocator, env_storage = VectorStringAllocator::new());
    VectorStringAllocator::reserve(&raw mut env_storage, VectorStringPairAllocatorString::size(env));
    let mut begin = VectorStringPairAllocatorString::begin_const(env);
    let end = VectorStringPairAllocatorString::end_const(env);
    while !eq_wrap_iter_wrap_iter::<PairStringBasicStringConstStringBasicStringConst>(begin, end) {
        {
            let parts = begin.deref();
            let key = &raw const (*parts).first;
            let value = &raw const (*parts).second;
            rt::object!(basic_string<i8>, entry = <basic_string<i8>>::construct_copy(key));
            <basic_string<i8>>::add_assign_i8(entry, b'=' as i8);
            <basic_string<i8>>::add_assign(entry, value);
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut env_storage, entry);
        }
        __wrap_iter::<*const PairStringBasicStringConstStringBasicStringConst>::inc(&raw mut begin);
    }
    rt::scoped!(VectorI8PtrAllocator, envp = VectorI8PtrAllocator::new());
    VectorI8PtrAllocator::reserve(&raw mut envp, VectorStringAllocator::size(&raw const env_storage).wrapping_add(1));
    for s in rt::each(
        VectorStringAllocator::begin(&raw mut env_storage).__i,
        VectorStringAllocator::end(&raw mut env_storage).__i,
    ) {
        VectorI8PtrAllocator::push_back_move_move(&raw mut envp, <basic_string<i8>>::data_mut(s));
    }
    VectorI8PtrAllocator::push_back_move_move(&raw mut envp, std::ptr::null_mut::<i8>());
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
        <basic_string<i8>>::c_str(executable),
        actions,
        attr,
        VectorI8PtrAllocator::data(&raw mut argv),
        VectorI8PtrAllocator::data(&raw mut envp),
    );
    posix_spawn_file_actions_destroy(actions);
    posix_spawnattr_destroy(attr);
    close(err_pipe[1]);
    if rc != 0 {
        close(err_pipe[0]);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"posix_spawn: ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                strerror(rc),
            );
            <basic_string<i8>>::assign_move(&raw mut (*ret).error, t_2.live());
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
        let n = read(err_pipe[0], buffer as *mut rt::c_void, size_of::<[i8; 8192]>());
        if n > 0 {
            let room = max_stderr.wrapping_sub(max_stderr.min(<basic_string<i8>>::size(&raw const (*ret).stderr_text)));
            <basic_string<i8>>::append_with_n(&raw mut (*ret).stderr_text, buffer as *const i8, room.min(n as usize));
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
