// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/run-all-unittests.cc

use std::ptr;
use crate::imports::{
    __errno_location, _exit_2, close, dup2, fcntl_2, fflush, fork, getpgrp, getpid, kill, open64, parse_command_line,
    pipe, stderr, stdout, strcmp, waitpid, write,
};
use crate::include::v8_initialization::V8;
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, add_string, add_string_string, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use crate::src::base::logging::{check, check_eq, check_ge, check_ne};
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::init_fuzz_test;
use crate::third_party::googletest::src::googlemock::src::gmock::init_google_mock_with_argc;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, EnvironmentSetupShouldBeSpelledSetUp, add_global_test_environment, run_all_tests,
};
use crate::third_party::googletest::src::googletest::src::gtest::{FLAGS_GTEST_CATCH_EXCEPTIONS, FLAGS_GTEST_FILTER};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::FLAGS_GTEST_DEATH_TEST_STYLE;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCEnvironment {
    pub base: Environment,
}

rt::derives!(CppGCEnvironment, base: Environment);

impl CppGCEnvironment {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Environment::new() };
        this.vptr = Ptr::new(rt::table!(CPP_GC_ENVIRONMENT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Environment::destroy(self); }

    #[inline]
    pub unsafe fn set_up(&self) {
        // Initialize the process for cppgc with an arbitrary page allocator. This
        // has to survive as long as the process, so it's ok to leak the allocator
        // here.
        let p = rt::operator_new(size_of::<PageAllocator>()).cast::<PageAllocator>();
        p.construct();
        initialize_process(p.cast(), 0);
    }

    #[inline]
    pub unsafe fn tear_down(&self) { shutdown_process(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCEnvironmentVtable {
    pub destroy: unsafe fn(*mut CppGCEnvironment),
    pub delete: unsafe fn(*mut CppGCEnvironment),
    pub set_up: unsafe fn(*mut CppGCEnvironment),
    pub tear_down: unsafe fn(*mut CppGCEnvironment),
    pub setup: unsafe fn(*mut CppGCEnvironment) -> *mut EnvironmentSetupShouldBeSpelledSetUp,
}

pub static CPP_GC_ENVIRONMENT_VTABLE: rt::Const<(rt::VTable<CppGCEnvironmentVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppGCEnvironmentVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { (*p0).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Environment).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn extract_fork_server_flag(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>) -> bool {
    if *argc <= 1 {
        return false;
    }
    let mut found = false;
    let mut write_idx: i32 = 1;
    let mut read_idx: i32 = 1;
    while read_idx < *argc {
        if strcmp((*argv.offset(read_idx as isize)).raw(), c"--fork-server".as_ptr()) == 0 {
            found = true;
        } else {
            let v = write_idx;
            write_idx = v.wrapping_add(1);
            *argv.offset(v as isize).m() = *argv.offset(read_idx as isize);
        }
        read_idx += 1;
    }
    *argv.offset(write_idx as isize).m() = Ptr::null();
    *argc.m() = write_idx;
    found
}

pub unsafe fn write_all(fd: i32, data: Ptr<rt::c_void>, len: usize) -> bool {
    let mut ptr = data.cast::<i8>();
    let mut remaining = len;
    while remaining > 0 {
        let written = write(fd, ptr.raw() as *const rt::c_void, remaining);
        if written < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            return false;
        }
        ptr = ptr.offset(written);
        remaining = remaining.wrapping_sub(written as usize);
    }
    true
}

pub unsafe fn read_line(fd: i32, line: Ptr<string>) -> bool {
    line.clear();
    let mut ch: i8 = 0;
    loop {
        let n = read(fd, ch.p().raw() as *mut rt::c_void, 1);
        if n < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            return false;
        }
        if n == 0 {
            return false;
        }
        if ch as u8 == b'\n' {
            return true;
        }
        line.push_back(ch);
    }
}

pub unsafe fn drain_pipes(ctrl_fd: i32, out_fd: i32, err_fd: i32, out_str: Ptr<string>, err_str: Ptr<string>) -> bool {
    let mut fds: [pollfd; 3] = [
        pollfd { fd: out_fd, events: 1, revents: 0 },
        pollfd { fd: err_fd, events: 1, revents: 0 },
        pollfd { fd: ctrl_fd, events: 1, revents: 0 },
    ];
    let mut open_fds: i32 = 2;
    rt::local!(buf, [i8; 4096]);
    while open_fds > 0 {
        if poll(fds.p().raw() as *mut pollfd, 3, -1) < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            break;
        }
        if fds[2].revents != 0 {
            return false;
        }
        for i in 0..2i32 {
            if fds.p().cast::<pollfd>().offset(i as isize).fd < 0
                || fds.p().cast::<pollfd>().offset(i as isize).revents == 0
            {
                continue;
            }
            let n = read(fds.p().cast::<pollfd>().offset(i as isize).fd, buf.raw() as *mut rt::c_void, rt::len(buf));
            if n > 0 {
                (if i == 0 { out_str } else { err_str }).append_with_n(buf.cast(), n as usize);
            } else if n == 0 || *__errno_location() != 4 {
                fds.p().cast::<pollfd>().offset(i as isize).m().fd = -1;
                open_fds = open_fds.wrapping_sub(1);
            }
        }
    }
    true
}

/// Runs a persistent fork-server loop over the original stdin/stdout pipes:
///   Request (on stdin):   "<gtest_filter>\n"
///   Response (on stdout): "RES <exit_code> <stdout_len> <stderr_len>\n"
///                         followed by <stdout_len> raw stdout bytes and
///                         <stderr_len> raw stderr bytes.
///   <exit_code> is the child's exit status, or -<signal> if terminated by a
///   signal (matching Python's subprocess.Popen.returncode convention).
///   The protocol is synchronous (one request in flight at a time). Any
///   activity or EOF on the control pipe while a child is running indicates
///   that the parent testrunner aborted or died and makes the server kill
///   the child and exit without a response (hence e.g.
///   "echo Foo.bar | v8_unittests --fork-server" produces no output).
pub unsafe fn run_fork_server() -> i32 {
    fflush((*stdout.p()).raw());
    fflush((*stderr.p()).raw());
    let ctrl_in_fd = fcntl_2(0, 1030, 0);
    let ctrl_out_fd = fcntl_2(1, 1030, 0);
    check_ge!(ctrl_in_fd, 0, c"ctrl_in_fd >= 0");
    check_ge!(ctrl_out_fd, 0, c"ctrl_out_fd >= 0");
    let devnull = open64(c"/dev/null".as_ptr(), 2);
    check_ge!(devnull, 0, c"devnull >= 0");
    check_ne!(dup2(devnull, 0), -1, c"dup2(devnull, 0) != -1");
    check_ne!(dup2(devnull, 1), -1, c"dup2(devnull, 1) != -1");
    close(devnull);
    rt::scoped!(string, test_filter = string::new());
    while read_line(ctrl_in_fd, test_filter.p()) {
        if test_filter.empty() {
            continue;
        }
        let mut out_pipe = rt::room!([i32; 2]);
        let mut err_pipe = rt::room!([i32; 2]);
        check_eq!(pipe(out_pipe.p().raw() as *mut i32), 0, c"pipe(out_pipe) == 0");
        check_eq!(pipe(err_pipe.p().raw() as *mut i32), 0, c"pipe(err_pipe) == 0");
        let pid = fork();
        check_ge!(pid, 0, c"pid >= 0");
        if pid == 0 {
            close(ctrl_in_fd);
            close(ctrl_out_fd);
            close(out_pipe[0]);
            close(err_pipe[0]);
            check_ne!(dup2(out_pipe[1], 1), -1, c"dup2(out_pipe[1], 1) != -1");
            check_ne!(dup2(err_pipe[1], 2), -1, c"dup2(err_pipe[1], 2) != -1");
            close(out_pipe[1]);
            close(err_pipe[1]);
            FLAGS_GTEST_FILTER.p().assign_str_str_2(test_filter.p());
            let ret_ = run_all_tests();
            // Flush all open FILE* streams before LSan, which calls _exit() on leaks.
            fflush(ptr::null_mut());
            // Skip static destructors in the disposable child process.
            _exit_2(ret_);
        }
        close(out_pipe[1]);
        close(err_pipe[1]);
        rt::scoped!(string, stdout_data = string::new());
        rt::scoped!(string, stderr_data = string::new());
        let parent_alive = drain_pipes(ctrl_in_fd, out_pipe[0], err_pipe[0], stdout_data.p(), stderr_data.p());
        close(out_pipe[0]);
        close(err_pipe[0]);
        if !parent_alive {
            if getpgrp() == getpid() {
                // Under the testrunner, the server is always its own process group
                // leader (start_new_session). Kill the whole group, including the
                // child, any grandchildren and ourselves.
                kill(0, 9);
            } else {
                kill(pid, 9);
                while waitpid(pid, ptr::null_mut(), 0) < 0 && *__errno_location() == 4 {}
            }
            break;
        }
        let mut status: i32 = 0;
        let mut waited: i32 = 0;
        while {
            waited = waitpid(pid, status.p().raw(), 0);
            waited
        } < 0
            && *__errno_location() == 4
        {}
        let mut exit_code: i32 = -1;
        if waited == pid {
            if (status & 0x7f) == 0 {
                exit_code = (status & 0xff00) >> 8;
            } else if ((status & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
                exit_code = -(status & 0x7f);
            }
        }
        let mut header = rt::room!(string);
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), exit_code);
            rt::object!(string, t_5 = add_str(c"RES ".p(), t.live()));
            rt::object!(string, t_4 = add_string(t_5, c" ".p()));
            rt::temp!(t_6, string);
            rt::object!(
                string,
                t_3 = add_string_string(t_4, {
                    to_string_usize(t_6.p().raw(), stdout_data.size());
                    t_6.live()
                })
            );
            rt::object!(string, t_2 = add_string(t_3, c" ".p()));
            rt::temp!(t_7, string);
            rt::object!(
                string,
                t_8 = add_string_string(t_2, {
                    to_string_usize(t_7.p().raw(), stderr_data.size());
                    t_7.live()
                })
            );
            add_string(header.p(), t_8, c"\n".p());
        }
        let _header = rt::guard(header.p());
        if !write_all(ctrl_out_fd, header.data_mut().cast(), header.size())
            || !write_all(ctrl_out_fd, stdout_data.data_mut().cast(), stdout_data.size())
            || !write_all(ctrl_out_fd, stderr_data.data_mut().cast(), stderr_data.size())
        {
            break;
        }
    }
    close(ctrl_in_fd);
    close(ctrl_out_fd);
    // The server itself never ran a test, so skip static destructors and
    // sanitizer exit hooks (e.g. LSan). Children run their own LSan check
    // before calling _exit().
    _exit_2(0)
}

pub unsafe fn main_(mut argc: i32, mut argv: Ptr<Ptr<i8>>) -> i32 {
    // Strip --fork-server before init_google_mock records argv for death tests.
    let use_fork_server = extract_fork_server_flag(argc.p(), argv);
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p().m() = false;
    // Most V8 unit-tests are multi-threaded, so enable thread-safe death-tests.
    FLAGS_GTEST_DEATH_TEST_STYLE.p().assign_str_2(c"threadsafe".p());
    init_google_mock_with_argc(argc.p(), argv);
    add_global_test_environment(
        rt::new_at(rt::operator_new(size_of::<CppGCEnvironment>()).cast::<CppGCEnvironment>(), CppGCEnvironment::new())
            .cast(),
    );
    V8::set_flags_from_command_line(argc.p(), argv, true);
    V8::initialize_external_startup_data(*argv.add(0));
    check!(
        V8::initialize_icu_default_location(*argv.add(0), Ptr::null()),
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    {
        rt::temp!(t, vector<Ptr<i8>, allocator<Ptr<i8>>>);
        parse_command_line(t.p().raw(), argc, argv.raw());
        t.live();
    }
    init_fuzz_test(argc.p(), argv.p(), string_view::new());
    if use_fork_server {
        return run_fork_server();
    }
    run_all_tests()
}
