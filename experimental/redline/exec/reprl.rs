// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/reprl.cc, experimental/redline/exec/reprl.h

use std::ptr;
use crate::experimental::redline::base::log::{redline_warn, string_printf};
use crate::experimental::redline::base::time_util::monotonic_now_us;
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
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::mutex::once_flag;
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorStringPairString, vector};
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::resource::{RLIMIT_CORE, rlimit};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use rt::{Place as _, Ptr, Text as _};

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
    pub argv_storage: vector<string, allocator<string>>,
    pub env_storage: vector<string, allocator<string>>,
    pub argv: vector<Ptr<i8>, allocator<Ptr<i8>>>,
    pub envp: vector<Ptr<i8>, allocator<Ptr<i8>>>,
    pub random_args: vector<string, allocator<string>>,
    pub pinned: bool,
    /// parent -> child (fd 102)
    pub script_channel: unique_ptr<DataChannel, default_delete<DataChannel>>,
    /// child -> parent (fd 103)
    pub fuzzout_channel: unique_ptr<DataChannel, default_delete<DataChannel>>,
    pub stdout_channel: unique_ptr<DataChannel, default_delete<DataChannel>>,
    pub stderr_channel: unique_ptr<DataChannel, default_delete<DataChannel>>,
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
    pub executable: string,
    /// without argv[0]
    pub args: vector<string, allocator<string>>,
    /// Complete environment of the child (this class adds nothing itself).
    pub env: VectorStringPairString,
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
    pub random_args: function<*mut vector<string, allocator<string>>>,
}

impl rt::Destroy for ReprlChildOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReprlChildOptions) { ReprlChildOptions::destroy(&*this) }
}

impl ReprlChildOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            executable: string::new(),
            args: vector::new(),
            env: VectorStringPairString::new(),
            capture_stdout: true,
            capture_stderr: true,
            max_execs_before_respawn: 1000,
            startup_timeout_us: 60 * 1000 * 1000,
            random_args: function::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            executable: string::new_move(other.executable.p()),
            args: vector::new_move(other.args.p()),
            env: VectorStringPairString::new_move(other.env.p()),
            capture_stdout: other.capture_stdout,
            capture_stderr: other.capture_stderr,
            max_execs_before_respawn: other.max_execs_before_respawn,
            startup_timeout_us: other.startup_timeout_us,
            random_args: function::new_move(other.random_args.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.random_args.destroy();
        self.env.destroy_2();
        self.args.destroy_2();
        self.executable.destroy();
    }
}

impl ReprlChild {
    #[inline]
    pub unsafe fn is_running(&self) -> bool { self.pid != 0 }

    #[inline]
    pub unsafe fn pid(&self) -> i32 { self.pid }

    #[inline]
    pub unsafe fn execs_since_spawn(&self) -> i32 { self.execs_since_spawn }

    #[inline]
    pub unsafe fn total_spawns(&self) -> usize { self.total_spawns }

    #[inline]
    pub unsafe fn pinned(&self) -> bool { self.pinned }

    /// Executions since the last draw of random flags.
    #[inline]
    pub unsafe fn execs_since_draw(&self) -> i32 { self.execs_since_draw }

    /// The random flags of the current (or last) child, and all its flags.
    #[inline]
    pub unsafe fn random_args(&self) -> Ptr<vector<string, allocator<string>>> { self.random_args.p() }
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

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"reprl".as_ptr()));

pub unsafe fn errno(ret: Ptr<string>, what: Ptr<i8>) {
    string_printf(ret, c"%s: %s".p(), rt::va!(what, Ptr::new(strerror(*__errno_location()))));
}

pub unsafe fn read_exact(fd: i32, dst: Ptr<rt::c_void>, len: usize) -> bool {
    let mut p = dst.cast::<u8>();
    let mut remaining = len;
    while remaining > 0 {
        let n = read(fd, p.raw() as *mut rt::c_void, remaining);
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

pub unsafe fn write_exact(fd: i32, src: Ptr<rt::c_void>, len: usize) -> bool {
    let mut p = src.cast::<u8>();
    let mut remaining = len;
    while remaining > 0 {
        let n = write(fd, p.raw() as *const rt::c_void, remaining);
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
        Ptr::to(&mut InitializeProcessOnceClosure { _empty: 0 }),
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
    pub unsafe fn call(&self) {
        let devnull = open64(c"/dev/null".as_ptr(), 2 | 0o2000000);
        if devnull >= 0 {
            {
                let mut t = rt::room!([i32; 4]);
                *t.p().cast::<i32>().m() = CHILD_CTRL_IN;
                *t.p().cast::<i32>().add(1).m() = CHILD_CTRL_OUT;
                *t.p().cast::<i32>().add(2).m() = CHILD_DATA_IN;
                *t.p().cast::<i32>().add(3).m() = CHILD_DATA_OUT;
                let range = initializer_list::<i32>::of(t.p().raw());
                for fd in rt::values(range.begin(), range.end()) {
                    dup3(devnull, fd, 0o2000000);
                }
            }
            close(devnull);
        }
        rt::signal(13i32, rt::fn_from_address::<Option<unsafe fn(i32)>>(1));
    }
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
    pub mapping: Ptr<i8>,
}

impl DataChannel {
    #[inline]
    pub unsafe fn create(name: Ptr<i8>, error: Ptr<string>) -> unique_ptr<Self, default_delete<Self>> {
        let fd = memfd_create(name.raw(), 1 | 2);
        if fd < 0 {
            {
                rt::object!(string, t = errno(c"memfd_create".p()));
                error.assign_move(t);
            }
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if ftruncate(fd, MAX_DATA_SIZE as isize) != 0 {
            {
                rt::object!(string, t = errno(c"ftruncate".p()));
                error.assign_move(t);
            }
            close(fd);
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        // Seal the size of the file to the size of our mapping. A child cannot
        // shrink the file, which would make the mapping fault with SIGBUS. A child
        // also cannot grow it: a write past the end fails with EPERM. Thus each
        // channel uses at most MAX_DATA_SIZE of memory.
        if fcntl_2(fd, 1033, 2 | 4) != 0 {
            {
                rt::object!(string, t = errno(c"fcntl(F_ADD_SEALS)".p()));
                error.assign_move(t);
            }
            close(fd);
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mapping = Ptr::new(mmap(ptr::null_mut(), MAX_DATA_SIZE, 1 | 2, 1, fd, 0));
        if mapping == Ptr::new(usize::MAX as *mut rt::c_void) {
            {
                rt::object!(string, t = errno(c"mmap".p()));
                error.assign_move(t);
            }
            close(fd);
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::with_ptr(rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            Self::new(fd, mapping.cast()),
        ))
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        munmap(self.mapping.raw() as *mut rt::c_void, MAX_DATA_SIZE);
        close(self.fd);
    }

    #[inline]
    pub unsafe fn fd(&self) -> i32 { self.fd }

    #[inline]
    pub unsafe fn mapping(&self) -> Ptr<i8> { self.mapping }

    #[inline]
    pub unsafe fn rewind(&self) { lseek(self.fd, 0, 0); }

    #[inline]
    pub unsafe fn content(&self) -> string_view {
        let mut pos = lseek(self.fd, 0, 1);
        if pos < 0 {
            pos = 0;
        }
        let size = (pos as usize).min(MAX_DATA_SIZE);
        string_view::with_value(self.mapping, size)
    }

    #[inline]
    pub unsafe fn new(fd: i32, mapping: Ptr<i8>) -> Self { Self { fd, mapping } }
}

impl ReprlChild {
    pub unsafe fn create(
        options: Ptr<ReprlChildOptions>,
        error: Ptr<string>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        initialize_process_once();
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, child = {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            rt::scoped!(ReprlChildOptions, t = ReprlChildOptions::new_move(options));
            p.construct(t.p());
            unique_ptr::<Self, default_delete<Self>>::with_ptr(p)
        });
        if !child.initialize(error) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(child.p())
    }

    pub unsafe fn construct(&self, options: Ptr<ReprlChildOptions>) {
        self.m().options = ReprlChildOptions::new_move(options);
        self.m().argv_storage = vector::<string, allocator<string>>::new();
        self.m().env_storage = vector::<string, allocator<string>>::new();
        self.m().argv = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().envp = vector::<Ptr<i8>, allocator<Ptr<i8>>>::new();
        self.m().random_args = vector::<string, allocator<string>>::new();
        self.m().pinned = false;
        self.m().script_channel = unique_ptr::<DataChannel, default_delete<DataChannel>>::new();
        self.m().fuzzout_channel = unique_ptr::<DataChannel, default_delete<DataChannel>>::new();
        self.m().stdout_channel = unique_ptr::<DataChannel, default_delete<DataChannel>>::new();
        self.m().stderr_channel = unique_ptr::<DataChannel, default_delete<DataChannel>>::new();
        self.m().pid = 0;
        self.m().ctrl_in = -1;
        self.m().ctrl_out = -1;
        self.m().execs_since_spawn = 0;
        self.m().execs_since_draw = 0;
        self.m().total_spawns = 0;
        self.m().total_executions = 0;
    }

    pub unsafe fn destroy(&self) {
        self.kill();
        self.stderr_channel.destroy::<(), (), (), ()>();
        self.stdout_channel.destroy::<(), (), (), ()>();
        self.fuzzout_channel.destroy::<(), (), (), ()>();
        self.script_channel.destroy::<(), (), (), ()>();
        self.random_args.destroy_2();
        self.envp.destroy();
        self.argv.destroy();
        self.env_storage.destroy_2();
        self.argv_storage.destroy_2();
        self.options.destroy();
    }

    pub unsafe fn initialize(&self, error: Ptr<string>) -> bool {
        if self.options.executable.empty() {
            error.assign_str_2(c"No target executable given".p());
            return false;
        }
        if access(self.options.executable.c_str().raw(), 1) != 0 {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"Target executable %s is not executable: %s".p(),
                        rt::va!(self.options.executable.c_str(), Ptr::new(strerror(*__errno_location())))
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        self.build_argv();
        let begin = self.options.env.begin_mut();
        let end = self.options.env.end_mut();
        while !eq_wrap_iter(begin, end) {
            {
                let parts = begin.deref();
                let key = parts.first.p();
                let value = parts.second.p();
                rt::scoped!(string, entry = string::new_copy(key));
                entry.add_assign_i8(b'=' as i8);
                entry.add_assign(value);
                self.env_storage.push_back(entry.p());
            }
            begin.inc();
        }
        for s in rt::each(self.env_storage.begin_mut().__i, self.env_storage.end_mut().__i) {
            self.envp.push_back_move(s.data_mut());
        }
        self.envp.push_back_move(Ptr::null());
        self.script_channel.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(DataChannel::create(c"redline_reprl_script".p(), error)).0,
        ));
        if !self.script_channel.to_bool() {
            return false;
        }
        self.fuzzout_channel.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(DataChannel::create(c"redline_reprl_fuzzout".p(), error)).0,
        ));
        if !self.fuzzout_channel.to_bool() {
            return false;
        }
        if self.options.capture_stdout {
            self.stdout_channel.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(DataChannel::create(c"redline_reprl_stdout".p(), error)).0,
            ));
            if !self.stdout_channel.to_bool() {
                return false;
            }
        }
        if self.options.capture_stderr {
            self.stderr_channel.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(DataChannel::create(c"redline_reprl_stderr".p(), error)).0,
            ));
            if !self.stderr_channel.to_bool() {
                return false;
            }
        }
        true
    }

    pub unsafe fn on_child_terminated(&self) {
        if self.pid == 0 {
            return;
        }
        self.m().pid = 0;
        close(self.ctrl_in);
        close(self.ctrl_out);
        self.m().ctrl_out = -1;
        self.m().ctrl_in = -1;
    }

    /// Terminates the current child, if any.
    pub unsafe fn kill(&self) {
        if self.pid == 0 {
            return;
        }
        kill(self.pid.wrapping_neg(), 9);
        kill(self.pid, 9);
        let mut status: i32 = 0;
        while waitpid(self.pid, status.p().raw(), 0) < 0 && *__errno_location() == 4 {}
        self.on_child_terminated();
    }

    /// Builds argv from the executable, random_args and the options.
    pub unsafe fn build_argv(&self) {
        self.argv_storage.clear_2();
        self.argv.clear();
        self.argv_storage.push_back_copy_3(self.options.executable.p());
        {
            rt::object!(vector<string, allocator<string>>, range = self.current_args());
            for arg in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                self.argv_storage.push_back_copy_3(arg);
            }
        }
        for s in rt::each(self.argv_storage.begin_mut().__i, self.argv_storage.end_mut().__i) {
            self.argv.push_back_move(s.data_mut());
        }
        self.argv.push_back_move(Ptr::null());
    }

    pub unsafe fn current_args(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new_copy_vector(self.random_args.p());
        let _args = rt::guard(ret);
        ret.insert_copy_with_last_wrap_iter_ptr_2(
            __wrap_iter::from_ptr(ret.end_mut()),
            self.options.args.begin(),
            self.options.args.end(),
        );
        core::mem::forget(_args);
    }

    /// Keeps the random flags of the current child for the next children,
    /// until pin(false). Most executions run pinned (the reruns and the
    /// minimizer), so most respawns happen there. Thus pin(false) kills the
    /// child if its flags ran max_execs_before_respawn executions.
    pub unsafe fn pin_(&self, pinned: bool) {
        self.m().pinned = pinned;
        // The respawns while pinned kept the flags. Replace a child whose flags
        // are as old as the respawn limit: the next child draws new flags.
        if !pinned
            && self.options.random_args.to_bool()
            && self.options.max_execs_before_respawn > 0
            && self.execs_since_draw >= self.options.max_execs_before_respawn
        {
            self.kill();
        }
    }

    pub unsafe fn spawn(&self, error: Ptr<string>) -> bool {
        // A new child gets new random flags, unless they are pinned. The first
        // child always gets them.
        if self.options.random_args.to_bool() && (!self.pinned || self.total_spawns == 0) {
            {
                rt::object!(vector<string, allocator<string>>, t = self.options.random_args.call());
                self.random_args.assign_move_move(t);
            }
            self.m().execs_since_draw = 0;
            self.build_argv();
        }
        let mut child_to_parent: [i32; 2] = [-1, -1];
        let mut parent_to_child: [i32; 2] = [-1, -1];
        if pipe2(child_to_parent.p().raw() as *mut i32, 0o2000000) != 0 {
            {
                rt::object!(string, t = errno(c"pipe2".p()));
                error.assign_move(t);
            }
            return false;
        }
        if pipe2(parent_to_child.p().raw() as *mut i32, 0o2000000) != 0 {
            {
                rt::object!(string, t = errno(c"pipe2".p()));
                error.assign_move(t);
            }
            close(child_to_parent[0]);
            close(child_to_parent[1]);
            return false;
        }
        // posix_spawn uses vfork semantics on Linux, which is what makes
        // respawning cheap. All descriptors we own are O_CLOEXEC, so only the
        // explicitly dup2'ed ones survive the exec.
        rt::local!(actions, posix_spawn_file_actions_t);
        posix_spawn_file_actions_init(actions.raw());
        posix_spawn_file_actions_adddup2(actions.raw(), parent_to_child[0], CHILD_CTRL_IN);
        posix_spawn_file_actions_adddup2(actions.raw(), child_to_parent[1], CHILD_CTRL_OUT);
        posix_spawn_file_actions_adddup2(actions.raw(), self.script_channel.fd(), CHILD_DATA_IN);
        posix_spawn_file_actions_adddup2(actions.raw(), self.fuzzout_channel.fd(), CHILD_DATA_OUT);
        posix_spawn_file_actions_addopen(actions.raw(), 0, c"/dev/null".as_ptr(), 0, 0);
        if self.stdout_channel.to_bool() {
            posix_spawn_file_actions_adddup2(actions.raw(), self.stdout_channel.fd(), 1);
        } else {
            posix_spawn_file_actions_addopen(actions.raw(), 1, c"/dev/null".as_ptr(), 1, 0);
        }
        if self.stderr_channel.to_bool() {
            posix_spawn_file_actions_adddup2(actions.raw(), self.stderr_channel.fd(), 2);
        } else {
            posix_spawn_file_actions_addopen(actions.raw(), 2, c"/dev/null".as_ptr(), 1, 0);
        }
        rt::local!(attr, posix_spawnattr_t);
        posix_spawnattr_init(attr.raw());
        // Start the child with a clean signal mask and default dispositions
        // (we ignore SIGPIPE ourselves, the child should not inherit that).
        rt::local!(empty_set, __sigset_t);
        sigemptyset(empty_set.raw());
        posix_spawnattr_setsigmask(attr.raw(), empty_set.raw());
        rt::local!(default_set, __sigset_t);
        sigemptyset(default_set.raw());
        sigaddset(default_set.raw(), 13);
        posix_spawnattr_setsigdefault(attr.raw(), default_set.raw());
        posix_spawnattr_setpgroup(attr.raw(), 0);
        posix_spawnattr_setflags(attr.raw(), 8 | 4 | 2);
        let mut pid: i32 = 0;
        let rc = posix_spawn(
            pid.p().raw(),
            (*self.argv.index_mut(0)).raw(),
            actions.raw(),
            attr.raw(),
            self.argv.data_mut().raw(),
            self.envp.data_mut().raw(),
        );
        posix_spawn_file_actions_destroy(actions.raw());
        posix_spawnattr_destroy(attr.raw());
        close(child_to_parent[1]);
        close(parent_to_child[0]);
        if rc != 0 {
            close(child_to_parent[0]);
            close(parent_to_child[1]);
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"posix_spawn(%s) failed: %s".p(),
                        rt::va!(*self.argv.index_mut(0), Ptr::new(strerror(rc)))
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        self.m().pid = pid;
        self.m().ctrl_in = child_to_parent[0];
        self.m().ctrl_out = parent_to_child[1];
        self.m().execs_since_spawn = 0;
        self.m().total_spawns = self.total_spawns.wrapping_add(1);
        // No core dumps from the target: with crashes being the point of the
        // exercise they would fill the disk. Doing this from the parent keeps
        // core dumps enabled for redline itself.
        let mut no_core = rlimit { rlim_cur: 0, rlim_max: 0 };
        if prlimit(self.pid, RLIMIT_CORE, no_core.p().raw(), ptr::null_mut()) != 0 {
            redline_warn!(*LOG.p(), c"prlimit(RLIMIT_CORE) failed: %s".p(), Ptr::new(strerror(*__errno_location())));
        }
        // HELO handshake.
        let startup_deadline = monotonic_now_us().wrapping_add(self.options.startup_timeout_us);
        let mut res: i32 = 0;
        loop {
            let now = monotonic_now_us();
            let remaining_ms: i32 = if now >= startup_deadline {
                0
            } else {
                (startup_deadline.wrapping_sub(now).wrapping_add(999) / 1000).min(2147483647) as i32
            };
            let mut pfd = pollfd { fd: self.ctrl_in, events: 1, revents: 0 };
            res = poll(pfd.p().raw(), 1, remaining_ms);
            if res < 0 && *__errno_location() == 4 {
                continue;
            }
            break;
        }
        let mut helo: [i8; 4] = [0, 0, 0, 0];
        if res != 1 || !read_exact(self.ctrl_in, helo.p().cast(), 4) {
            rt::scoped!(string, output = string::new());
            if self.stderr_channel.to_bool() {
                output.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_string_view(
                        self.stderr_channel.content(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
            }
            self.kill();
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"Did not receive HELO from target %s (%s). Is it built with v8_redline=true? stderr: %s".p(),
                        rt::va!(
                            *self.argv.index_mut(0),
                            if res == 0 { c"timeout".p() } else { c"child exited".p() },
                            output.c_str()
                        )
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
        if rt::memcmp(helo.p().cast::<rt::c_void>(), c"HELO".p().cast::<rt::c_void>(), 4usize) != 0 {
            self.kill();
            error.assign_str_2(c"Received invalid HELO message from target".p());
            return false;
        }
        if !write_exact(self.ctrl_out, c"HELO".p().cast(), 4) {
            self.kill();
            {
                rt::object!(string, t = errno(c"Failed to send HELO reply".p()));
                error.assign_move(t);
            }
            return false;
        }
        // Detect targets that re-enable core dumps themselves.
        let mut core_limit = rlimit { rlim_cur: 0, rlim_max: 0 };
        if prlimit(self.pid, RLIMIT_CORE, ptr::null(), core_limit.p().raw()) == 0
            && (core_limit.rlim_cur != 0 || core_limit.rlim_max != 0)
        {
            self.kill();
            error.assign_str_2(c"Target raised RLIMIT_CORE; refusing to fuzz it".p());
            return false;
        }
        true
    }

    pub unsafe fn collect_output(&self, result: Ptr<Execution>) {
        result.fuzzout.assign_move(Ptr::to(
            &mut rt::scoped(string::with_string_view(self.fuzzout_channel.content(), rt::zeroed!(allocator<i8>))).0,
        ));
        if self.stdout_channel.to_bool() {
            result.stdout_output.assign_move(Ptr::to(
                &mut rt::scoped(string::with_string_view(self.stdout_channel.content(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
        if self.stderr_channel.to_bool() {
            result.stderr_output.assign_move(Ptr::to(
                &mut rt::scoped(string::with_string_view(self.stderr_channel.content(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
    }

    /// Executes `script`, spawning a child first if none is running. Returns
    /// true if the execution happened (whatever its outcome). Returns false
    /// on an infrastructure failure (cannot spawn, protocol violation) with a
    /// description in *error; the child, if any, has been killed in that case
    /// and the next call will spawn a fresh one.
    pub unsafe fn execute(
        &self,
        script: string_view,
        timeout_us: usize,
        result: Ptr<Execution>,
        error: Ptr<string>,
    ) -> bool {
        result.assign_move(Ptr::to(&mut rt::scoped(Execution::new()).0));
        if script.size() > MAX_DATA_SIZE {
            {
                rt::object!(string, t = string_printf(c"Script too large (%zu bytes)".p(), rt::va!(script.size())));
                error.assign_move(t);
            }
            return false;
        }
        if timeout_us > MAX_TIMEOUT_US {
            error.assign_str_2(c"Timeout too large".p());
            return false;
        }
        if self.pid != 0
            && self.options.max_execs_before_respawn > 0
            && self.execs_since_spawn >= self.options.max_execs_before_respawn
        {
            self.kill();
        }
        // Reset the file positions so the child can simply read(2) and write(2).
        self.script_channel.rewind();
        self.fuzzout_channel.rewind();
        if self.stdout_channel.to_bool() {
            self.stdout_channel.rewind();
        }
        if self.stderr_channel.to_bool() {
            self.stderr_channel.rewind();
        }
        if self.pid == 0 && !self.spawn(error) {
            return false;
        }
        memcpy(
            self.script_channel.mapping().raw() as *mut rt::c_void,
            script.data().raw() as *const rt::c_void,
            script.size(),
        );
        let mut script_size = script.size();
        if !write_exact(self.ctrl_out, c"exec".p().cast(), 4) || !write_exact(self.ctrl_out, script_size.p().cast(), 8)
        {
            // The child may have died between executions.
            let mut status: i32 = 0;
            if waitpid(self.pid, status.p().raw(), 1) == self.pid {
                self.on_child_terminated();
                if (status & 0x7f) == 0 {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"Child unexpectedly exited with status %d between executions".p(),
                            rt::va!((status & 0xff00) >> 8)
                        )
                    );
                    error.assign_move(t);
                } else {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"Child unexpectedly terminated with signal %d between executions".p(),
                            rt::va!(status & 0x7f)
                        )
                    );
                    error.assign_move(t);
                }
                return false;
            }
            rt::object!(string, message = errno(c"Failed to send command to child".p()));
            self.kill();
            error.assign_str_str_2(message);
            return false;
        }
        self.m().total_executions = self.total_executions.wrapping_add(1);
        self.m().execs_since_spawn = self.execs_since_spawn.wrapping_add(1);
        self.m().execs_since_draw = self.execs_since_draw.wrapping_add(1);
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
            let mut pfd = pollfd { fd: self.ctrl_in, events: 1, revents: 0 };
            res = poll(pfd.p().raw(), 1, remaining_ms);
            if res < 0 && *__errno_location() == 4 {
                continue;
            }
            break;
        }
        result.m().exec_time_us = monotonic_now_us().wrapping_sub(start);
        if res == 0 {
            self.kill();
            result.m().outcome = Outcome::TimedOut;
            self.collect_output(result);
            return true;
        }
        if res < 0 {
            rt::object!(string, message = errno(c"poll".p()));
            self.kill();
            error.assign_str_str_2(message);
            return false;
        }
        let mut status: i32 = 0;
        let mut rv: isize = 0;
        loop {
            rv = read(self.ctrl_in, status.p().raw() as *mut rt::c_void, 4);
            if !(rv < 0 && *__errno_location() == 4) {
                break;
            }
        }
        if rv < 0 {
            rt::object!(string, message = errno(c"Failed to read from control pipe".p()));
            self.kill();
            error.assign_str_str_2(message);
            return false;
        }
        if rv != 4 {
            // EOF: most likely the child crashed. Reap it; waitpid may not succeed
            // immediately after the pipe closed, so retry briefly.
            let mut wait_status: i32 = 0;
            let mut reaped = false;
            let wait_deadline = monotonic_now_us().wrapping_add(timeout_us.max(1000000));
            while monotonic_now_us() < wait_deadline {
                let r = waitpid(self.pid, wait_status.p().raw(), 1);
                if r == self.pid {
                    reaped = true;
                    break;
                }
                if r < 0 && *__errno_location() != 4 {
                    break;
                }
                usleep(10);
            }
            if !reaped {
                self.kill();
                error.assign_str_2(c"Child in unexpected state after execution".p());
                return false;
            }
            self.on_child_terminated();
            if (wait_status & 0x7f) == 0 {
                status = ((wait_status & 0xff00) >> 8) << 8;
            } else if ((wait_status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
                status = wait_status & 0x7f;
            } else {
                {
                    rt::object!(
                        string,
                        t = string_printf(c"waitpid returned unexpected child state %d".p(), rt::va!(wait_status))
                    );
                    error.assign_move(t);
                }
                return false;
            }
        }
        if status < 0 {
            self.kill();
            {
                rt::object!(string, t = string_printf(c"Child reported invalid status %d".p(), rt::va!(status)));
                error.assign_move(t);
            }
            return false;
        }
        status &= 0xffff;
        let signal_number = status & 0xff;
        let exit_code = (status >> 8) & 0xff;
        if signal_number != 0 {
            result.m().outcome = Outcome::Crashed;
            result.m().signal = signal_number;
            // A child that reported a signal in-band cannot be trusted anymore.
            if self.pid != 0 {
                self.kill();
            }
        } else {
            result.m().exit_code = exit_code;
            result.m().outcome = if exit_code == 0 { Outcome::Succeeded } else { Outcome::Failed };
        }
        self.collect_output(result);
        true
    }
}
