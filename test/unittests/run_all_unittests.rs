// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/run-all-unittests.cc

use crate::imports::{
    ParseCommandLine, __errno_location, _exit, close, dup2, fcntl_c695b, fflush, fork, getpgrp, getpid, kill,
    open64_a3272, pipe, stderr, stdout, strcmp, waitpid, write,
};
use crate::include::v8_initialization::V8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i8_ptr;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::poll2::poll;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::page_allocator::PageAllocator;
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpNEImpl_i32_i32};
use crate::src::heap::cppgc_internal::platform::{InitializeProcess, ShutdownProcess};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::InitFuzzTest;
use crate::third_party::googletest::src::googlemock::src::gmock::InitGoogleMock_i32_ptr_i8_ptr_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AddGlobalTestEnvironment, Environment, Environment_Setup_should_be_spelled_SetUp, RUN_ALL_TESTS,
};
use crate::third_party::googletest::src::googletest::src::gtest::{FLAGS_gtest_catch_exceptions, FLAGS_gtest_filter};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::FLAGS_gtest_death_test_style;
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCEnvironment {
    pub base: Environment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCEnvironment_vtable {
    pub destroy: unsafe fn(*mut CppGCEnvironment),
    pub delete: unsafe fn(*mut CppGCEnvironment),
    pub SetUp: unsafe fn(*mut CppGCEnvironment),
    pub TearDown: unsafe fn(*mut CppGCEnvironment),
    pub Setup: unsafe fn(*mut CppGCEnvironment) -> *mut Environment_Setup_should_be_spelled_SetUp,
}

pub static CppGCEnvironment_VTABLE: rt::Const<(rt::VTable<CppGCEnvironment_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppGCEnvironment_vtable {
        destroy: CppGCEnvironment::dtor,
        delete: |p0| unsafe {
            CppGCEnvironment::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: CppGCEnvironment::SetUp,
        TearDown: CppGCEnvironment::TearDown,
        Setup: |p0| unsafe { Environment::Setup(p0 as *mut Environment) },
    },
},));

impl CppGCEnvironment {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Environment::new() };
        this.base.vptr = &raw const CppGCEnvironment_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Environment::dtor(this as *mut Environment); }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        // Initialize the process for cppgc with an arbitrary page allocator. This
        // has to survive as long as the process, so it's ok to leak the allocator
        // here.
        let p_1 = rt::operator_new(size_of::<PageAllocator>()) as *mut PageAllocator;
        PageAllocator::ctor(p_1);
        InitializeProcess(p_1 as *mut crate::include::v8_platform::PageAllocator, 0);
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { ShutdownProcess(); }
}

pub unsafe fn ExtractForkServerFlag(argc: *mut i32, argv: *mut *mut i8) -> bool {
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
            let v_1 = write_idx;
            write_idx = v_1.wrapping_add(1);
            *argv.offset(v_1 as isize) = *argv.offset(read_idx as isize);
        }
        read_idx = read_idx.wrapping_add(1);
    }
    *argv.offset(write_idx as isize) = std::ptr::null_mut::<i8>();
    *argc = write_idx;
    found
}

pub unsafe fn WriteAll(fd: i32, data: *const rt::c_void, len: usize) -> bool {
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

pub unsafe fn ReadLine(fd: i32, line: *mut basic_string<i8>) -> bool {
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

pub unsafe fn DrainPipes(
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
                <basic_string<i8>>::append_i8_ptr_usize(
                    if i == 0 { out_str } else { err_str },
                    buf as *const i8,
                    n as usize,
                );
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
///   "echo Foo.Bar | v8_unittests --fork-server" produces no output).
pub unsafe fn RunForkServer() -> i32 {
    fflush(*stdout.p());
    fflush(*stderr.p());
    let ctrl_in_fd = fcntl_c695b(0, 1030, 0);
    let ctrl_out_fd = fcntl_c695b(1, 1030, 0);
    let _cmp = CmpGEImpl_i32_i32(ctrl_in_fd, 0);
    rt::check!(_cmp, V8_Fatal, c"ctrl_in_fd >= 0");
    let _cmp = CmpGEImpl_i32_i32(ctrl_out_fd, 0);
    rt::check!(_cmp, V8_Fatal, c"ctrl_out_fd >= 0");
    let devnull = open64_a3272(c"/dev/null".as_ptr(), 2);
    let _cmp = CmpGEImpl_i32_i32(devnull, 0);
    rt::check!(_cmp, V8_Fatal, c"devnull >= 0");
    let _cmp = CmpNEImpl_i32_i32(dup2(devnull, 0), -1);
    rt::check!(_cmp, V8_Fatal, c"dup2(devnull, 0) != -1");
    let _cmp = CmpNEImpl_i32_i32(dup2(devnull, 1), -1);
    rt::check!(_cmp, V8_Fatal, c"dup2(devnull, 1) != -1");
    close(devnull);
    rt::local!(test_filter, basic_string<i8>);
    <basic_string<i8>>::ctor(test_filter);
    let _test_filter = rt::guard(test_filter);
    while ReadLine(ctrl_in_fd, test_filter) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(test_filter) {
            continue;
        }
        let mut out_pipe = rt::room!([i32; 2]);
        let mut err_pipe = rt::room!([i32; 2]);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(pipe(&raw mut out_pipe as *mut i32), 0);
        rt::check!(_cmp, V8_Fatal, c"pipe(out_pipe) == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(pipe(&raw mut err_pipe as *mut i32), 0);
        rt::check!(_cmp, V8_Fatal, c"pipe(err_pipe) == 0");
        let pid = fork();
        let _cmp = CmpGEImpl_i32_i32(pid, 0);
        rt::check!(_cmp, V8_Fatal, c"pid >= 0");
        if pid == 0 {
            close(ctrl_in_fd);
            close(ctrl_out_fd);
            close(out_pipe[0]);
            close(err_pipe[0]);
            let _cmp = CmpNEImpl_i32_i32(dup2(out_pipe[1], 1), -1);
            rt::check!(_cmp, V8_Fatal, c"dup2(out_pipe[1], 1) != -1");
            let _cmp = CmpNEImpl_i32_i32(dup2(err_pipe[1], 2), -1);
            rt::check!(_cmp, V8_Fatal, c"dup2(err_pipe[1], 2) != -1");
            close(out_pipe[1]);
            close(err_pipe[1]);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_filter.p(), test_filter);
            let ret_ = RUN_ALL_TESTS();
            // Flush all open FILE* streams before LSan, which calls _exit() on leaks.
            fflush(std::ptr::null_mut::<_IO_FILE>());
            // Skip static destructors in the disposable child process.
            _exit(ret_);
        }
        close(out_pipe[1]);
        close(err_pipe[1]);
        rt::local!(stdout_data, basic_string<i8>);
        <basic_string<i8>>::ctor(stdout_data);
        let _stdout_data = rt::guard(stdout_data);
        rt::local!(stderr_data, basic_string<i8>);
        <basic_string<i8>>::ctor(stderr_data);
        let _stderr_data = rt::guard(stderr_data);
        let parent_alive = DrainPipes(ctrl_in_fd, out_pipe[0], err_pipe[0], stdout_data, stderr_data);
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
            } else if (status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 {
                exit_code = (status & 0x7f).wrapping_neg();
            }
        }
        let mut header = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"RES ".as_ptr(), {
                                                to_string_i32(t_6.p(), exit_code);
                                                t_6.live()
                                            });
                                            t_5.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                {
                                    to_string_usize(t_7.p(), <basic_string<i8>>::__Cr_size_const_a6eef(stdout_data));
                                    t_7.live()
                                },
                            );
                            t_3.live()
                        },
                        c" ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    to_string_usize(t_8.p(), <basic_string<i8>>::__Cr_size_const_a6eef(stderr_data));
                    t_8.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut header, t_1.live(), c"\n".as_ptr());
        }
        let _header = rt::guard(&raw mut header);
        if !WriteAll(
            ctrl_out_fd,
            <basic_string<i8>>::__Cr_data_2ff9e(&raw mut header) as *const rt::c_void,
            <basic_string<i8>>::__Cr_size_const_a6eef(&raw const header),
        ) || !WriteAll(
            ctrl_out_fd,
            <basic_string<i8>>::__Cr_data_2ff9e(stdout_data) as *const rt::c_void,
            <basic_string<i8>>::__Cr_size_const_a6eef(stdout_data),
        ) || !WriteAll(
            ctrl_out_fd,
            <basic_string<i8>>::__Cr_data_2ff9e(stderr_data) as *const rt::c_void,
            <basic_string<i8>>::__Cr_size_const_a6eef(stderr_data),
        ) {
            break;
        }
    }
    close(ctrl_in_fd);
    close(ctrl_out_fd);
    // The server itself never ran a test, so skip static destructors and
    // sanitizer exit hooks (e.g. LSan). Children run their own LSan check
    // before calling _exit().
    _exit(0)
}

pub unsafe fn main_(mut argc: i32, mut argv: *mut *mut i8) -> i32 {
    // Strip --fork-server before InitGoogleMock records argv for death tests.
    let use_fork_server = ExtractForkServerFlag(&raw mut argc, argv);
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_gtest_catch_exceptions.p() = false;
    // Most V8 unit-tests are multi-threaded, so enable thread-safe death-tests.
    <basic_string<i8>>::op_assign_i8_ptr(FLAGS_gtest_death_test_style.p(), c"threadsafe".as_ptr());
    InitGoogleMock_i32_ptr_i8_ptr_ptr(&raw mut argc, argv);
    AddGlobalTestEnvironment(rt::new_at(
        rt::operator_new(size_of::<CppGCEnvironment>()) as *mut CppGCEnvironment,
        CppGCEnvironment::new(),
    ) as *mut Environment);
    V8::SetFlagsFromCommandLine(&raw mut argc, argv, true);
    V8::InitializeExternalStartupData(*argv.add(0));
    rt::check!(
        V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()),
        V8_Fatal,
        c"v8::V8::InitializeICUDefaultLocation(argv[0])"
    );
    {
        rt::temp!(t_2, vector_i8_ptr);
        ParseCommandLine(t_2.p(), argc, argv);
        t_2.live();
    }
    InitFuzzTest(&raw mut argc, &raw mut argv, basic_string_view::<i8, char_traits_i8>::new());
    if use_fork_server {
        return RunForkServer();
    }
    RUN_ALL_TESTS()
}
