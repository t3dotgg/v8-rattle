// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/reprl.cc, experimental/redline/exec/reprl.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::log::{redline_warn, string_printf};
use crate::experimental::redline::base::time_util::monotonic_now_us;
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::experimental::redline::copies::lib::mutex::call_once_initialize_process_once_closure;
use crate::experimental::redline::exec::execution::{Execution, Outcome};
use crate::imports::{
    __errno_location, access, close, dup3, fcntl_2, ftruncate, kill, lseek, memfd_create, mmap, munmap, open64, pipe2,
    posix_spawn, posix_spawn_file_actions_adddup2, posix_spawn_file_actions_addopen, posix_spawn_file_actions_destroy,
    posix_spawn_file_actions_init, posix_spawnattr_destroy, posix_spawnattr_init, posix_spawnattr_setflags,
    posix_spawnattr_setpgroup, posix_spawnattr_setsigdefault, posix_spawnattr_setsigmask, prlimit, sigaddset,
    sigemptyset, strerror, usleep, waitpid, write,
};
use crate::lib::functional::function;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{UniquePtrDataChannel, UniquePtrReprlChild, allocator};
use crate::lib::mutex::once_flag;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{VectorI8PtrAllocator, VectorStringAllocator, VectorStringPairAllocatorString};
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

/// Drives one target process over the REPRL ("read-eval-print-reset-loop")
/// protocol implemented by d8 when built with v8_redline=true. This is a C++
/// port of Fuzzilli's libreprl and speaks exactly the same protocol:
///
///  - The child is started with four well-known file descriptors:
///      100: control pipe, child reads commands ("exec" + 8 byte script size)
///      101: control pipe, child writes a 4 byte status word per execution
///      102: data channel, child reads the script source
///      103: data channel, child writes redline('REDLINE_PRINT') output
///    plus an "SHM_ID" environment variable naming the coverage bitmap.
///  - After startup the child writes "HELO" on 101 and expects "HELO" on 100.
///  - Per execution the parent writes the script into the 102 channel, sends
///    "exec" and the size, waits for the status word (or a timeout, or EOF
///    which means the child died). The status word is `exit_code << 8`;
///    children that die report their wait status (signal in the low byte).
///  - The same child is reused for many executions; it is killed on timeouts,
///    crashes, and after max_execs_before_respawn executions.
///
/// Instances are not thread-safe: use one per worker thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReprlChild {
    pub options: ReprlChildOptions,
    pub argv_storage: VectorStringAllocator,
    pub env_storage: VectorStringAllocator,
    pub argv: VectorI8PtrAllocator,
    pub envp: VectorI8PtrAllocator,
    pub random_args: VectorStringAllocator,
    pub pinned: bool,
    /// parent -> child (fd 102)
    pub script_channel: UniquePtrDataChannel,
    /// child -> parent (fd 103)
    pub fuzzout_channel: UniquePtrDataChannel,
    pub stdout_channel: UniquePtrDataChannel,
    pub stderr_channel: UniquePtrDataChannel,
    pub pid: i32,
    /// we read status words here
    pub ctrl_in: i32,
    /// we write commands here
    pub ctrl_out: i32,
    pub execs_since_spawn: i32,
    pub execs_since_draw: i32,
    pub total_spawns: usize,
    pub total_executions: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReprlChildOptions {
    pub executable: basic_string<i8>,
    /// without argv[0]
    pub args: VectorStringAllocator,
    /// Complete environment of the child (this class adds nothing itself).
    pub env: VectorStringPairAllocatorString,
    pub capture_stdout: bool,
    pub capture_stderr: bool,
    /// Kill and respawn the child after this many executions to bound the
    /// amount of state that accumulates in the target. 0 disables this.
    pub max_execs_before_respawn: i32,
    /// How long to wait for the HELO handshake after spawning.
    pub startup_timeout_us: usize,
    /// If set, each new child gets the flags that this function returns,
    /// before `args`, so that a flag in `args` wins. While the child is
    /// pinned (pin()), a new child gets the flags of the last one instead.
    /// pin(false) kills a child whose flags ran max_execs_before_respawn
    /// executions, so that the next child gets new flags.
    pub random_args: function<*mut VectorStringAllocator>,
}

impl rt::Destroy for ReprlChildOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReprlChildOptions) { ReprlChildOptions::destroy(this) }
}

impl ReprlChildOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).executable);
        (*this).args = VectorStringAllocator::new();
        (*this).env = VectorStringPairAllocatorString::new();
        (*this).capture_stdout = true;
        (*this).capture_stderr = true;
        (*this).max_execs_before_respawn = 1000;
        (*this).startup_timeout_us = 60 * 1000 * 1000;
        (*this).random_args = <function<*mut VectorStringAllocator>>::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).executable, &raw mut (*p1).executable);
        (*this).args = VectorStringAllocator::new_move(&raw mut (*p1).args);
        (*this).env = VectorStringPairAllocatorString::new_move(&raw mut (*p1).env);
        (*this).capture_stdout = (*p1).capture_stdout;
        (*this).capture_stderr = (*p1).capture_stderr;
        (*this).max_execs_before_respawn = (*p1).max_execs_before_respawn;
        (*this).startup_timeout_us = (*p1).startup_timeout_us;
        (*this).random_args = <function<*mut VectorStringAllocator>>::new_move(&raw mut (*p1).random_args);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function<*mut VectorStringAllocator>>::destroy(&raw mut (*this).random_args);
        VectorStringPairAllocatorString::destroy_5(&raw mut (*this).env);
        VectorStringAllocator::destroy_2(&raw mut (*this).args);
        <basic_string<i8>>::destroy(&raw mut (*this).executable);
    }
}

impl ReprlChild {
    #[inline]
    pub unsafe fn is_running(this: *const Self) -> bool { (*this).pid != 0 }

    #[inline]
    pub unsafe fn pid(this: *const Self) -> i32 { (*this).pid }

    #[inline]
    pub unsafe fn execs_since_spawn(this: *const Self) -> i32 { (*this).execs_since_spawn }

    #[inline]
    pub unsafe fn total_spawns(this: *const Self) -> usize { (*this).total_spawns }

    #[inline]
    pub unsafe fn pinned(this: *const Self) -> bool { (*this).pinned }

    /// Executions since the last draw of random flags.
    #[inline]
    pub unsafe fn execs_since_draw(this: *const Self) -> i32 { (*this).execs_since_draw }

    /// The random flags of the current (or last) child, and all its flags.
    #[inline]
    pub unsafe fn random_args(this: *const Self) -> *const VectorStringAllocator { &raw const (*this).random_args }
}

/// Well-known file descriptor numbers on the child side.
pub const CHILD_CTRL_IN: i32 = 100;

pub const CHILD_CTRL_OUT: i32 = 101;

pub const CHILD_DATA_IN: i32 = 102;

pub const CHILD_DATA_OUT: i32 = 103;

/// Maximum size of a data channel (and thus of a script / of captured
/// output). Same value as Fuzzilli's REPRL_MAX_DATA_SIZE.
pub const MAX_DATA_SIZE: usize = 16 << 20;

/// poll(2) takes an int number of milliseconds.
pub const MAX_TIMEOUT_US: usize = 2147483647 * 1000;

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"reprl".as_ptr());

pub unsafe fn errno(ret: *mut basic_string<i8>, what: *const i8) {
    string_printf(ret, c"%s: %s".as_ptr(), rt::va!(what, strerror(*__errno_location())));
}

pub unsafe fn read_exact(fd: i32, dst: *mut rt::c_void, len: usize) -> bool {
    let mut p = dst as *mut u8;
    let mut remaining = len;
    while remaining > 0 {
        let n = read(fd, p as *mut rt::c_void, remaining);
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            return false;
        }
        if n == 0 {
            return false;
        }
        p = p.offset(n);
        remaining = remaining.wrapping_sub(n as usize);
    }
    true
}

pub unsafe fn write_exact(fd: i32, src: *const rt::c_void, len: usize) -> bool {
    let mut p = src as *const u8;
    let mut remaining = len;
    while remaining > 0 {
        let n = write(fd, p as *const rt::c_void, remaining);
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            return false;
        }
        p = p.offset(n);
        remaining = remaining.wrapping_sub(n as usize);
    }
    true
}

/// Reserves the well-known fds once per process so that no other descriptor
/// of ours can collide with them (which would break the dup2 dance during
/// spawning), and ignores SIGPIPE since we may write to a pipe whose child
/// has already died.
pub unsafe fn initialize_process_once() {
    call_once_initialize_process_once_closure(
        INITIALIZE_PROCESS_ONCE_ONCE.p(),
        &mut InitializeProcessOnceClosure { _empty: 0 },
    );
}

pub static INITIALIZE_PROCESS_ONCE_ONCE: rt::Global<once_flag> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeProcessOnceClosure {
    pub _empty: u8,
}

impl InitializeProcessOnceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let devnull = open64(c"/dev/null".as_ptr(), 2 | 0o2000000);
        if devnull >= 0 {
            {
                let mut t = rt::room!([i32; 4]);
                *(&raw mut t as *mut i32) = CHILD_CTRL_IN;
                *(&raw mut t as *mut i32).add(1) = CHILD_CTRL_OUT;
                *(&raw mut t as *mut i32).add(2) = CHILD_DATA_IN;
                *(&raw mut t as *mut i32).add(3) = CHILD_DATA_OUT;
                let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 4 };
                for fd in rt::values(range.begin(), range.end()) {
                    dup3(devnull, fd, 0o2000000);
                }
            }
            close(devnull);
        }
        rt::signal(13i32, rt::fn_from_address::<Option<unsafe fn(i32)>>(1));
    }
}

impl Call for InitializeProcessOnceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { InitializeProcessOnceClosure::call(this) }
}

/// A unidirectional channel for larger amounts of data, implemented as a
/// RAM-backed file whose descriptor is shared with the child and which is
/// mapped into our address space. Because the child's descriptor is a dup of
/// ours, both share the file offset: the child simply read(2)s / write(2)s
/// and we learn how much it wrote from lseek(SEEK_CUR).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataChannel {
    pub fd: i32,
    pub mapping: *mut i8,
}

impl DataChannel {
    #[inline]
    pub unsafe fn create(name: *const i8, error: *mut basic_string<i8>) -> UniquePtrDataChannel {
        let fd = memfd_create(name, 1 | 2);
        if fd < 0 {
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"memfd_create".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return UniquePtrDataChannel::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if ftruncate(fd, MAX_DATA_SIZE as isize) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"ftruncate".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            close(fd);
            return UniquePtrDataChannel::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Seal the size of the file to the size of our mapping. A child cannot
        // shrink the file, which would make the mapping fault with SIGBUS. A child
        // also cannot grow it: a write past the end fails with EPERM. Thus each
        // channel uses at most MAX_DATA_SIZE of memory.
        if fcntl_2(fd, 1033, 2 | 4) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"fcntl(F_ADD_SEALS)".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            close(fd);
            return UniquePtrDataChannel::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mapping = mmap(std::ptr::null_mut::<rt::c_void>(), MAX_DATA_SIZE, 1 | 2, 1, fd, 0);
        if mapping == usize::MAX as *mut rt::c_void {
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"mmap".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            close(fd);
            return UniquePtrDataChannel::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrDataChannel::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(fd, mapping as *mut i8),
        ))
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        munmap((*this).mapping as *mut rt::c_void, MAX_DATA_SIZE);
        close((*this).fd);
    }

    #[inline]
    pub unsafe fn fd(this: *const Self) -> i32 { (*this).fd }

    #[inline]
    pub unsafe fn mapping(this: *mut Self) -> *mut i8 { (*this).mapping }

    #[inline]
    pub unsafe fn rewind(this: *mut Self) { lseek((*this).fd, 0, 0); }

    #[inline]
    pub unsafe fn content(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        let mut pos = lseek((*this).fd, 0, 1);
        if pos < 0 {
            pos = 0;
        }
        let size = (pos as usize).min(MAX_DATA_SIZE);
        basic_string_view::with_s((*this).mapping, size)
    }

    #[inline]
    pub unsafe fn new(fd: i32, mapping: *mut i8) -> Self { Self { fd, mapping } }
}

impl Destroy<(), (), (), 0, 0, 0> for DataChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DataChannel::destroy(this) }
}

impl ReprlChild {
    pub unsafe fn create(options: *mut ReprlChildOptions, error: *mut basic_string<i8>) -> UniquePtrReprlChild {
        initialize_process_once();
        rt::scoped!(
            UniquePtrReprlChild,
            child = {
                rt::temp!(t, ReprlChildOptions);
                let p = rt::operator_new(size_of::<Self>()) as *mut Self;
                ReprlChildOptions::construct_move(t.p(), options);
                Self::construct(p, t.live());
                UniquePtrReprlChild::with_p(p)
            }
        );
        if !Self::initialize(child.arrow(), error) {
            return UniquePtrReprlChild::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrReprlChild::new_move(&raw mut child)
    }

    pub unsafe fn construct(this: *mut Self, options: *mut ReprlChildOptions) {
        ReprlChildOptions::construct_move(&raw mut (*this).options, options);
        (*this).argv_storage = VectorStringAllocator::new();
        (*this).env_storage = VectorStringAllocator::new();
        (*this).argv = VectorI8PtrAllocator::new();
        (*this).envp = VectorI8PtrAllocator::new();
        (*this).random_args = VectorStringAllocator::new();
        (*this).pinned = false;
        (*this).script_channel = UniquePtrDataChannel::new();
        (*this).fuzzout_channel = UniquePtrDataChannel::new();
        (*this).stdout_channel = UniquePtrDataChannel::new();
        (*this).stderr_channel = UniquePtrDataChannel::new();
        (*this).pid = 0;
        (*this).ctrl_in = -1;
        (*this).ctrl_out = -1;
        (*this).execs_since_spawn = 0;
        (*this).execs_since_draw = 0;
        (*this).total_spawns = 0;
        (*this).total_executions = 0;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::kill(this);
        UniquePtrDataChannel::destroy_2::<()>(&raw mut (*this).stderr_channel);
        UniquePtrDataChannel::destroy_2::<()>(&raw mut (*this).stdout_channel);
        UniquePtrDataChannel::destroy_2::<()>(&raw mut (*this).fuzzout_channel);
        UniquePtrDataChannel::destroy_2::<()>(&raw mut (*this).script_channel);
        VectorStringAllocator::destroy_2(&raw mut (*this).random_args);
        VectorI8PtrAllocator::destroy(&raw mut (*this).envp);
        VectorI8PtrAllocator::destroy(&raw mut (*this).argv);
        VectorStringAllocator::destroy_2(&raw mut (*this).env_storage);
        VectorStringAllocator::destroy_2(&raw mut (*this).argv_storage);
        ReprlChildOptions::destroy(&raw mut (*this).options);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ReprlChild {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ReprlChild::destroy(this) }
}

impl ReprlChild {
    pub unsafe fn initialize(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        if <basic_string<i8>>::empty(&raw const (*this).options.executable) {
            <basic_string<i8>>::assign_str_2(error, c"No target executable given".as_ptr());
            return false;
        }
        if access(<basic_string<i8>>::c_str(&raw const (*this).options.executable), 1) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"Target executable %s is not executable: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(&raw const (*this).options.executable),
                        strerror(*__errno_location())
                    ),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        Self::build_argv(this);
        let mut begin = VectorStringPairAllocatorString::begin(&raw mut (*this).options.env);
        let end = VectorStringPairAllocatorString::end(&raw mut (*this).options.env);
        while !eq_wrap_iter::<PairStringBasicStringConstStringBasicStringConst>(begin, end) {
            {
                let parts = begin.deref() as *const PairStringBasicStringConstStringBasicStringConst;
                let key = &raw const (*parts).first;
                let value = &raw const (*parts).second;
                rt::object!(basic_string<i8>, entry = <basic_string<i8>>::construct_copy(key));
                <basic_string<i8>>::add_assign_i8(entry, b'=' as i8);
                <basic_string<i8>>::add_assign(entry, value);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).env_storage, entry);
            }
            __wrap_iter::<*mut PairStringBasicStringConstStringBasicStringConst>::inc_2(&raw mut begin);
        }
        for s in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).env_storage).__i,
            VectorStringAllocator::end(&raw mut (*this).env_storage).__i,
        ) {
            VectorI8PtrAllocator::push_back_move_move(&raw mut (*this).envp, <basic_string<i8>>::data_mut(s));
        }
        VectorI8PtrAllocator::push_back_move_move(&raw mut (*this).envp, std::ptr::null_mut::<i8>());
        UniquePtrDataChannel::assign_move_unique_ptr_move(
            &raw mut (*this).script_channel,
            &mut rt::scoped(DataChannel::create(c"redline_reprl_script".as_ptr(), error)).0,
        );
        if !(*this).script_channel.to_bool() {
            return false;
        }
        UniquePtrDataChannel::assign_move_unique_ptr_move(
            &raw mut (*this).fuzzout_channel,
            &mut rt::scoped(DataChannel::create(c"redline_reprl_fuzzout".as_ptr(), error)).0,
        );
        if !(*this).fuzzout_channel.to_bool() {
            return false;
        }
        if (*this).options.capture_stdout {
            UniquePtrDataChannel::assign_move_unique_ptr_move(
                &raw mut (*this).stdout_channel,
                &mut rt::scoped(DataChannel::create(c"redline_reprl_stdout".as_ptr(), error)).0,
            );
            if !(*this).stdout_channel.to_bool() {
                return false;
            }
        }
        if (*this).options.capture_stderr {
            UniquePtrDataChannel::assign_move_unique_ptr_move(
                &raw mut (*this).stderr_channel,
                &mut rt::scoped(DataChannel::create(c"redline_reprl_stderr".as_ptr(), error)).0,
            );
            if !(*this).stderr_channel.to_bool() {
                return false;
            }
        }
        true
    }

    pub unsafe fn on_child_terminated(this: *mut Self) {
        if (*this).pid == 0 {
            return;
        }
        (*this).pid = 0;
        close((*this).ctrl_in);
        close((*this).ctrl_out);
        (*this).ctrl_out = -1;
        (*this).ctrl_in = -1;
    }

    /// Terminates the current child, if any.
    pub unsafe fn kill(this: *mut Self) {
        if (*this).pid == 0 {
            return;
        }
        kill((*this).pid.wrapping_neg(), 9);
        kill((*this).pid, 9);
        let mut status: i32 = 0;
        while waitpid((*this).pid, &raw mut status, 0) < 0 && *__errno_location() == 4 {}
        Self::on_child_terminated(this);
    }

    /// Builds argv from the executable, random_args and the options.
    pub unsafe fn build_argv(this: *mut Self) {
        VectorStringAllocator::clear_2(&raw mut (*this).argv_storage);
        VectorI8PtrAllocator::clear(&raw mut (*this).argv);
        VectorStringAllocator::push_back_string_basic_string_2(
            &raw mut (*this).argv_storage,
            &raw const (*this).options.executable,
        );
        {
            rt::object!(VectorStringAllocator, range = Self::current_args(this));
            for arg in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*this).argv_storage, arg);
            }
        }
        for s in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).argv_storage).__i,
            VectorStringAllocator::end(&raw mut (*this).argv_storage).__i,
        ) {
            VectorI8PtrAllocator::push_back_move_move(&raw mut (*this).argv, <basic_string<i8>>::data_mut(s));
        }
        VectorI8PtrAllocator::push_back_move_move(&raw mut (*this).argv, std::ptr::null_mut::<i8>());
    }

    pub unsafe fn current_args(ret: *mut VectorStringAllocator, this: *const Self) {
        VectorStringAllocator::construct_copy_string(ret, &raw const (*this).random_args);
        let _args = rt::guard(ret);
        VectorStringAllocator::insert_with_last_string_ptr___wrap_iter(
            ret,
            __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(ret)),
            VectorStringAllocator::begin_const(&raw const (*this).options.args),
            VectorStringAllocator::end_const(&raw const (*this).options.args),
        );
        core::mem::forget(_args);
    }

    /// Keeps the random flags of the current child for the next children,
    /// until pin(false). Most executions run pinned (the reruns and the
    /// minimizer), so most respawns happen there. Thus pin(false) kills the
    /// child if its flags ran max_execs_before_respawn executions.
    pub unsafe fn pin_(this: *mut Self, pinned: bool) {
        (*this).pinned = pinned;
        // The respawns while pinned kept the flags. Replace a child whose flags
        // are as old as the respawn limit: the next child draws new flags.
        if !pinned
            && <function<*mut VectorStringAllocator>>::to_bool(&raw const (*this).options.random_args)
            && (*this).options.max_execs_before_respawn > 0
            && (*this).execs_since_draw >= (*this).options.max_execs_before_respawn
        {
            Self::kill(this);
        }
    }

    pub unsafe fn spawn(this: *mut Self, error: *mut basic_string<i8>) -> bool {
        // A new child gets new random flags, unless they are pinned. The first
        // child always gets them.
        if <function<*mut VectorStringAllocator>>::to_bool(&raw const (*this).options.random_args)
            && (!(*this).pinned || (*this).total_spawns == 0)
        {
            {
                rt::temp!(t, VectorStringAllocator);
                <function<*mut VectorStringAllocator>>::call_2(t.p(), &raw const (*this).options.random_args);
                VectorStringAllocator::assign_move_move(&raw mut (*this).random_args, t.live());
            }
            (*this).execs_since_draw = 0;
            Self::build_argv(this);
        }
        let mut child_to_parent: [i32; 2] = [-1, -1];
        let mut parent_to_child: [i32; 2] = [-1, -1];
        if pipe2(&raw mut child_to_parent as *mut i32, 0o2000000) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"pipe2".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        if pipe2(&raw mut parent_to_child as *mut i32, 0o2000000) != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"pipe2".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            close(child_to_parent[0]);
            close(child_to_parent[1]);
            return false;
        }
        // posix_spawn uses vfork semantics on Linux, which is what makes
        // respawning cheap. All descriptors we own are O_CLOEXEC, so only the
        // explicitly dup2'ed ones survive the exec.
        rt::local!(posix_spawn_file_actions_t, actions = posix_spawn_file_actions_init());
        posix_spawn_file_actions_adddup2(actions, parent_to_child[0], CHILD_CTRL_IN);
        posix_spawn_file_actions_adddup2(actions, child_to_parent[1], CHILD_CTRL_OUT);
        posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).script_channel.arrow()), CHILD_DATA_IN);
        posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).fuzzout_channel.arrow()), CHILD_DATA_OUT);
        posix_spawn_file_actions_addopen(actions, 0, c"/dev/null".as_ptr(), 0, 0);
        if (*this).stdout_channel.to_bool() {
            posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).stdout_channel.arrow()), 1);
        } else {
            posix_spawn_file_actions_addopen(actions, 1, c"/dev/null".as_ptr(), 1, 0);
        }
        if (*this).stderr_channel.to_bool() {
            posix_spawn_file_actions_adddup2(actions, DataChannel::fd((*this).stderr_channel.arrow()), 2);
        } else {
            posix_spawn_file_actions_addopen(actions, 2, c"/dev/null".as_ptr(), 1, 0);
        }
        rt::local!(posix_spawnattr_t, attr = posix_spawnattr_init());
        // Start the child with a clean signal mask and default dispositions
        // (we ignore SIGPIPE ourselves, the child should not inherit that).
        rt::local!(__sigset_t, empty_set = sigemptyset());
        posix_spawnattr_setsigmask(attr, empty_set);
        rt::local!(__sigset_t, default_set = sigemptyset());
        sigaddset(default_set, 13);
        posix_spawnattr_setsigdefault(attr, default_set);
        posix_spawnattr_setpgroup(attr, 0);
        posix_spawnattr_setflags(attr, 8 | 4 | 2);
        let mut pid: i32 = 0;
        let rc = posix_spawn(
            &raw mut pid,
            *VectorI8PtrAllocator::index(&raw mut (*this).argv, 0),
            actions,
            attr,
            VectorI8PtrAllocator::data(&raw mut (*this).argv),
            VectorI8PtrAllocator::data(&raw mut (*this).envp),
        );
        posix_spawn_file_actions_destroy(actions);
        posix_spawnattr_destroy(attr);
        close(child_to_parent[1]);
        close(parent_to_child[0]);
        if rc != 0 {
            close(child_to_parent[0]);
            close(parent_to_child[1]);
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"posix_spawn(%s) failed: %s".as_ptr(),
                    rt::va!(*VectorI8PtrAllocator::index(&raw mut (*this).argv, 0), strerror(rc)),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        (*this).pid = pid;
        (*this).ctrl_in = child_to_parent[0];
        (*this).ctrl_out = parent_to_child[1];
        (*this).execs_since_spawn = 0;
        (*this).total_spawns = (*this).total_spawns.wrapping_add(1);
        // No core dumps from the target: with crashes being the point of the
        // exercise they would fill the disk. Doing this from the parent keeps
        // core dumps enabled for redline itself.
        let no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
        if prlimit((*this).pid, RLIMIT_CORE, &raw const no_core, std::ptr::null_mut::<rlimit>()) != 0 {
            redline_warn!(*LOG.p(), c"prlimit(RLIMIT_CORE) failed: %s".as_ptr(), strerror(*__errno_location()));
        }
        // HELO handshake.
        let startup_deadline = monotonic_now_us().wrapping_add((*this).options.startup_timeout_us);
        let mut res: i32 = 0;
        loop {
            let now = monotonic_now_us();
            let remaining_ms: i32 = if now >= startup_deadline {
                0
            } else {
                (startup_deadline.wrapping_sub(now).wrapping_add(999) / 1000).min(2147483647) as i32
            };
            let mut pfd = pollfd { fd: (*this).ctrl_in, events: 1, revents: 0 };
            res = poll(&raw mut pfd, 1, remaining_ms);
            if res < 0 && *__errno_location() == 4 {
                continue;
            }
            break;
        }
        let mut helo: [i8; 4] = [0, 0, 0, 0];
        if res != 1 || !read_exact((*this).ctrl_in, &raw mut helo as *mut rt::c_void, 4) {
            rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
            if (*this).stderr_channel.to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        DataChannel::content((*this).stderr_channel.arrow()),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::assign_move(output, t.live());
                }
            }
            Self::kill(this);
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"Did not receive HELO from target %s (%s). Is it built with v8_redline=true? stderr: %s".as_ptr(),
                    rt::va!(
                        *VectorI8PtrAllocator::index(&raw mut (*this).argv, 0),
                        if res == 0 { c"timeout".as_ptr() } else { c"child exited".as_ptr() },
                        <basic_string<i8>>::c_str(output)
                    ),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        if rt::memcmp(&raw mut helo as *const rt::c_void, c"HELO".as_ptr() as *const rt::c_void, 4usize) != 0 {
            Self::kill(this);
            <basic_string<i8>>::assign_str_2(error, c"Received invalid HELO message from target".as_ptr());
            return false;
        }
        if !write_exact((*this).ctrl_out, c"HELO".as_ptr() as *const rt::c_void, 4) {
            Self::kill(this);
            {
                rt::temp!(t, basic_string<i8>);
                errno(t.p(), c"Failed to send HELO reply".as_ptr());
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        // Detect targets that re-enable core dumps themselves.
        let mut core_limit = rlimit { rlim_cur: 0, rlim_max: 0 };
        if prlimit((*this).pid, RLIMIT_CORE, std::ptr::null::<rlimit>(), &raw mut core_limit) == 0
            && (core_limit.rlim_cur != 0 || core_limit.rlim_max != 0)
        {
            Self::kill(this);
            <basic_string<i8>>::assign_str_2(error, c"Target raised RLIMIT_CORE; refusing to fuzz it".as_ptr());
            return false;
        }
        true
    }

    pub unsafe fn collect_output(this: *mut Self, result: *mut Execution) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(
                t.p(),
                DataChannel::content((*this).fuzzout_channel.arrow()),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::assign_move(&raw mut (*result).fuzzout, t.live());
        }
        if (*this).stdout_channel.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(
                    t.p(),
                    DataChannel::content((*this).stdout_channel.arrow()),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::assign_move(&raw mut (*result).stdout_output, t.live());
            }
        }
        if (*this).stderr_channel.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(
                    t.p(),
                    DataChannel::content((*this).stderr_channel.arrow()),
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::assign_move(&raw mut (*result).stderr_output, t.live());
            }
        }
    }

    /// Executes `script`, spawning a child first if none is running. Returns
    /// true if the execution happened (whatever its outcome). Returns false
    /// on an infrastructure failure (cannot spawn, protocol violation) with a
    /// description in *error; the child, if any, has been killed in that case
    /// and the next call will spawn a fresh one.
    pub unsafe fn execute(
        this: *mut Self,
        script: basic_string_view<i8, CharTraitsI8>,
        timeout_us: usize,
        result: *mut Execution,
        error: *mut basic_string<i8>,
    ) -> bool {
        {
            rt::temp!(t, Execution);
            Execution::construct(t.p());
            Execution::assign_move(result, t.live());
        }
        if script.size() > MAX_DATA_SIZE {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"Script too large (%zu bytes)".as_ptr(), rt::va!(script.size()));
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        if timeout_us > MAX_TIMEOUT_US {
            <basic_string<i8>>::assign_str_2(error, c"Timeout too large".as_ptr());
            return false;
        }
        if (*this).pid != 0
            && (*this).options.max_execs_before_respawn > 0
            && (*this).execs_since_spawn >= (*this).options.max_execs_before_respawn
        {
            Self::kill(this);
        }
        // Reset the file positions so the child can simply read(2) and write(2).
        DataChannel::rewind((*this).script_channel.arrow());
        DataChannel::rewind((*this).fuzzout_channel.arrow());
        if (*this).stdout_channel.to_bool() {
            DataChannel::rewind((*this).stdout_channel.arrow());
        }
        if (*this).stderr_channel.to_bool() {
            DataChannel::rewind((*this).stderr_channel.arrow());
        }
        if (*this).pid == 0 && !Self::spawn(this, error) {
            return false;
        }
        memcpy(
            DataChannel::mapping((*this).script_channel.arrow()) as *mut rt::c_void,
            script.data() as *const rt::c_void,
            script.size(),
        );
        let mut script_size = script.size();
        if !write_exact((*this).ctrl_out, c"exec".as_ptr() as *const rt::c_void, 4)
            || !write_exact((*this).ctrl_out, &raw mut script_size as *const rt::c_void, 8)
        {
            // The child may have died between executions.
            let mut status: i32 = 0;
            if waitpid((*this).pid, &raw mut status, 1) == (*this).pid {
                Self::on_child_terminated(this);
                if (status & 0x7f) == 0 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(
                            t.p(),
                            c"Child unexpectedly exited with status %d between executions".as_ptr(),
                            rt::va!((status & 0xff00) >> 8),
                        );
                        <basic_string<i8>>::assign_move(error, t.live());
                    }
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(
                            t.p(),
                            c"Child unexpectedly terminated with signal %d between executions".as_ptr(),
                            rt::va!(status & 0x7f),
                        );
                        <basic_string<i8>>::assign_move(error, t.live());
                    }
                }
                return false;
            }
            rt::object!(basic_string<i8>, message = errno(c"Failed to send command to child".as_ptr()));
            Self::kill(this);
            <basic_string<i8>>::assign_str_str_2(error, message);
            return false;
        }
        (*this).total_executions = (*this).total_executions.wrapping_add(1);
        (*this).execs_since_spawn = (*this).execs_since_spawn.wrapping_add(1);
        (*this).execs_since_draw = (*this).execs_since_draw.wrapping_add(1);
        // Wait for the status word, EOF (child died) or the timeout.
        let start = monotonic_now_us();
        let deadline = start.wrapping_add(timeout_us);
        let mut res: i32 = 0;
        loop {
            let now = monotonic_now_us();
            let remaining_ms: i32 = if now >= deadline {
                0
            } else {
                (deadline.wrapping_sub(now).wrapping_add(999) / 1000).min(2147483647) as i32
            };
            let mut pfd = pollfd { fd: (*this).ctrl_in, events: 1, revents: 0 };
            res = poll(&raw mut pfd, 1, remaining_ms);
            if res < 0 && *__errno_location() == 4 {
                continue;
            }
            break;
        }
        (*result).exec_time_us = monotonic_now_us().wrapping_sub(start);
        if res == 0 {
            Self::kill(this);
            (*result).outcome = Outcome::TimedOut;
            Self::collect_output(this, result);
            return true;
        }
        if res < 0 {
            rt::object!(basic_string<i8>, message = errno(c"poll".as_ptr()));
            Self::kill(this);
            <basic_string<i8>>::assign_str_str_2(error, message);
            return false;
        }
        let mut status: i32 = 0;
        let mut rv: isize = 0;
        loop {
            rv = read((*this).ctrl_in, &raw mut status as *mut rt::c_void, 4);
            if !(rv < 0 && *__errno_location() == 4) {
                break;
            }
        }
        if rv < 0 {
            rt::object!(basic_string<i8>, message = errno(c"Failed to read from control pipe".as_ptr()));
            Self::kill(this);
            <basic_string<i8>>::assign_str_str_2(error, message);
            return false;
        }
        if rv != 4 {
            // EOF: most likely the child crashed. Reap it; waitpid may not succeed
            // immediately after the pipe closed, so retry briefly.
            let mut wait_status: i32 = 0;
            let mut reaped = false;
            let wait_deadline = monotonic_now_us().wrapping_add(timeout_us.max(1000000));
            while monotonic_now_us() < wait_deadline {
                let r = waitpid((*this).pid, &raw mut wait_status, 1);
                if r == (*this).pid {
                    reaped = true;
                    break;
                }
                if r < 0 && *__errno_location() != 4 {
                    break;
                }
                usleep(10);
            }
            if !reaped {
                Self::kill(this);
                <basic_string<i8>>::assign_str_2(error, c"Child in unexpected state after execution".as_ptr());
                return false;
            }
            Self::on_child_terminated(this);
            if (wait_status & 0x7f) == 0 {
                status = ((wait_status & 0xff00) >> 8) << 8;
            } else if ((wait_status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
                status = wait_status & 0x7f;
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(t.p(), c"waitpid returned unexpected child state %d".as_ptr(), rt::va!(wait_status));
                    <basic_string<i8>>::assign_move(error, t.live());
                }
                return false;
            }
        }
        if status < 0 {
            Self::kill(this);
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"Child reported invalid status %d".as_ptr(), rt::va!(status));
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        status &= 0xffff;
        let signal_number = status & 0xff;
        let exit_code = (status >> 8) & 0xff;
        if signal_number != 0 {
            (*result).outcome = Outcome::Crashed;
            (*result).signal = signal_number;
            // A child that reported a signal in-band cannot be trusted anymore.
            if (*this).pid != 0 {
                Self::kill(this);
            }
        } else {
            (*result).exit_code = exit_code;
            (*result).outcome = if exit_code == 0 { Outcome::Succeeded } else { Outcome::Failed };
        }
        Self::collect_output(this, result);
        true
    }
}
