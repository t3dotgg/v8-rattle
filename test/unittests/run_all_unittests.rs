// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/run-all-unittests.cc

use crate::imports::{
    __errno_location, _exit_2, close, dup2, fcntl_2, fflush, fork, getpgrp, getpid, kill, open64, parse_command_line,
    pipe, stderr, stdout, strcmp, waitpid, write,
};
use crate::include::v8_platform;
use crate::include::v8_initialization::V8;
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI8PtrAllocator;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCEnvironment {
    pub base: Environment,
}

impl CppGCEnvironment {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Environment::new() };
        this.base.vptr = &raw const CPP_GC_ENVIRONMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Environment::destroy(this as *mut Environment); }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        // Initialize the process for cppgc with an arbitrary page allocator. This
        // has to survive as long as the process, so it's ok to leak the allocator
        // here.
        let p = rt::operator_new(size_of::<PageAllocator>()) as *mut PageAllocator;
        PageAllocator::construct(p);
        initialize_process(p as *mut v8_platform::PageAllocator, 0);
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) { shutdown_process(); }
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
    type_info: std::ptr::null(),
    slots: CppGCEnvironmentVtable {
        destroy: CppGCEnvironment::destroy,
        delete: |p0| unsafe {
            CppGCEnvironment::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: CppGCEnvironment::set_up,
        tear_down: CppGCEnvironment::tear_down,
        setup: |p0| unsafe { Environment::setup(p0 as *mut Environment) },
    },
},));

pub unsafe fn extract_fork_server_flag(argc: *mut i32, argv: *mut *mut i8) -> bool {
    if *argc <= 1 {
        return false;
    }
    let mut found = false;
    let mut write_idx: i32 = 1;
    let mut read_idx: i32 = 1;
    while read_idx < *argc {
        if strcmp(*argv.offset(read_idx as isize), c"--fork-server".as_ptr()) == 0 {
            found = true;
        } else {
            let v = write_idx;
            write_idx = v.wrapping_add(1);
            *argv.offset(v as isize) = *argv.offset(read_idx as isize);
        }
        read_idx += 1;
    }
    *argv.offset(write_idx as isize) = std::ptr::null_mut::<i8>();
    *argc = write_idx;
    found
}

pub unsafe fn write_all(fd: i32, data: *const rt::c_void, len: usize) -> bool {
    let mut ptr = data as *const i8;
    let mut remaining = len;
    while remaining > 0 {
        let written = write(fd, ptr as *const rt::c_void, remaining);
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

pub unsafe fn read_line(fd: i32, line: *mut basic_string<i8>) -> bool {
    <basic_string<i8>>::clear(line);
    let mut ch: i8 = 0;
    loop {
        let n = read(fd, &raw mut ch as *mut rt::c_void, 1);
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
        <basic_string<i8>>::push_back(line, ch);
    }
}

pub unsafe fn drain_pipes(
    ctrl_fd: i32,
    out_fd: i32,
    err_fd: i32,
    out_str: *mut basic_string<i8>,
    err_str: *mut basic_string<i8>,
) -> bool {
    let mut fds: [pollfd; 3] = [
        pollfd { fd: out_fd, events: 1, revents: 0 },
        pollfd { fd: err_fd, events: 1, revents: 0 },
        pollfd { fd: ctrl_fd, events: 1, revents: 0 },
    ];
    let mut open_fds: i32 = 2;
    rt::local!(buf, [i8; 4096]);
    while open_fds > 0 {
        if poll(&raw mut fds as *mut pollfd, 3, -1) < 0 {
            if *__errno_location() == 4 {
                continue;
            }
            break;
        }
        if fds[2].revents != 0 {
            return false;
        }
        for i in 0..2i32 {
            if (*(&raw mut fds as *mut pollfd).offset(i as isize)).fd < 0
                || (*(&raw mut fds as *mut pollfd).offset(i as isize)).revents == 0
            {
                continue;
            }
            let n = read(
                (*(&raw mut fds as *mut pollfd).offset(i as isize)).fd,
                buf as *mut rt::c_void,
                size_of::<[i8; 4096]>(),
            );
            if n > 0 {
                <basic_string<i8>>::append_with_n(if i == 0 { out_str } else { err_str }, buf as *const i8, n as usize);
            } else if n == 0 || *__errno_location() != 4 {
                (*(&raw mut fds as *mut pollfd).offset(i as isize)).fd = -1;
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
    fflush(*stdout.p());
    fflush(*stderr.p());
    let ctrl_in_fd = fcntl_2(0, 1030, 0);
    let ctrl_out_fd = fcntl_2(1, 1030, 0);
    check_ge!(ctrl_in_fd, 0, c"ctrl_in_fd >= 0");
    check_ge!(ctrl_out_fd, 0, c"ctrl_out_fd >= 0");
    let devnull = open64(c"/dev/null".as_ptr(), 2);
    check_ge!(devnull, 0, c"devnull >= 0");
    check_ne!(dup2(devnull, 0), -1, c"dup2(devnull, 0) != -1");
    check_ne!(dup2(devnull, 1), -1, c"dup2(devnull, 1) != -1");
    close(devnull);
    rt::object!(basic_string<i8>, test_filter = <basic_string<i8>>::construct());
    while read_line(ctrl_in_fd, test_filter) {
        if <basic_string<i8>>::empty(test_filter) {
            continue;
        }
        let mut out_pipe = rt::room!([i32; 2]);
        let mut err_pipe = rt::room!([i32; 2]);
        check_eq!(pipe(&raw mut out_pipe as *mut i32), 0, c"pipe(out_pipe) == 0");
        check_eq!(pipe(&raw mut err_pipe as *mut i32), 0, c"pipe(err_pipe) == 0");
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
            <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_FILTER.p(), test_filter);
            let ret_ = run_all_tests();
            // Flush all open FILE* streams before LSan, which calls _exit() on leaks.
            fflush(std::ptr::null_mut::<IOFILE>());
            // Skip static destructors in the disposable child process.
            _exit_2(ret_);
        }
        close(out_pipe[1]);
        close(err_pipe[1]);
        rt::object!(basic_string<i8>, stdout_data = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, stderr_data = <basic_string<i8>>::construct());
        let parent_alive = drain_pipes(ctrl_in_fd, out_pipe[0], err_pipe[0], stdout_data, stderr_data);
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
                while waitpid(pid, std::ptr::null_mut::<i32>(), 0) < 0 && *__errno_location() == 4 {}
            }
            break;
        }
        let mut status: i32 = 0;
        let mut waited: i32 = 0;
        while {
            waited = waitpid(pid, &raw mut status, 0);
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
        let mut header = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move_move(
                t_8.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_str_move(t_5.p(), c"RES ".as_ptr(), {
                                                to_string(t.p(), exit_code);
                                                t.live()
                                            });
                                            t_5.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                {
                                    to_string_usize(t_6.p(), <basic_string<i8>>::size(stdout_data));
                                    t_6.live()
                                },
                            );
                            t_3.live()
                        },
                        c" ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    to_string_usize(t_7.p(), <basic_string<i8>>::size(stderr_data));
                    t_7.live()
                },
            );
            add_move_str(&raw mut header, t_8.live(), c"\n".as_ptr());
        }
        let _header = rt::guard(&raw mut header);
        if !write_all(
            ctrl_out_fd,
            <basic_string<i8>>::data_mut(&raw mut header) as *const rt::c_void,
            <basic_string<i8>>::size(&raw const header),
        ) || !write_all(
            ctrl_out_fd,
            <basic_string<i8>>::data_mut(stdout_data) as *const rt::c_void,
            <basic_string<i8>>::size(stdout_data),
        ) || !write_all(
            ctrl_out_fd,
            <basic_string<i8>>::data_mut(stderr_data) as *const rt::c_void,
            <basic_string<i8>>::size(stderr_data),
        ) {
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

pub unsafe fn main_(mut argc: i32, mut argv: *mut *mut i8) -> i32 {
    // Strip --fork-server before init_google_mock records argv for death tests.
    let use_fork_server = extract_fork_server_flag(&raw mut argc, argv);
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p() = false;
    // Most V8 unit-tests are multi-threaded, so enable thread-safe death-tests.
    <basic_string<i8>>::assign_str_2(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"threadsafe".as_ptr());
    init_google_mock_with_argc(&raw mut argc, argv);
    add_global_test_environment(rt::new_at(
        rt::operator_new(size_of::<CppGCEnvironment>()) as *mut CppGCEnvironment,
        CppGCEnvironment::new(),
    ) as *mut Environment);
    V8::set_flags_from_command_line(&raw mut argc, argv, true);
    V8::initialize_external_startup_data(*argv.add(0));
    check!(
        V8::initialize_icu_default_location(*argv.add(0), std::ptr::null::<i8>()),
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    {
        rt::temp!(t, VectorI8PtrAllocator);
        parse_command_line(t.p(), argc, argv);
        t.live();
    }
    init_fuzz_test(&raw mut argc, &raw mut argv, basic_string_view::<i8, CharTraitsI8>::new());
    if use_fork_server {
        return run_fork_server();
    }
    run_all_tests()
}
