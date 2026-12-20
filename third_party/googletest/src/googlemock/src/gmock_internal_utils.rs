// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/src/gmock-internal-utils.cc

use crate::copies::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::cout;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_const_i8_ptr, vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::ctype::isspace;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Assert, FailureReporterInterface, FailureReporterInterface_FailureType, LogSeverity, WithoutMatchers,
    kErrorVerbosity, kInfoVerbosity, kWarning,
};
use crate::third_party::googletest::src::googlemock::src::gmock::FLAGS_gmock_verbose;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    Abort, GTEST_FATAL, GTestLog, GTestMutexLock, IsAlNum, IsAlpha, IsDigit, IsLower, IsUpper, MutexBase, ToLower,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetCurrentOsStackTraceExceptTop, IsTrue};

pub unsafe fn JoinAsKeyValueTuple(
    ret: *mut basic_string<i8>,
    names: *const vector_const_i8_ptr,
    values: *const vector_string,
) {
    if !IsTrue(vector_const_i8_ptr::size(names) == vector_string::size(values)) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googlemock/src/gmock-internal-utils.cc".as_ptr(),
                61,
            );
            op_shl_char_traits_i8_i8_ptr(
                GTestLog::GetStream(t_1.live()),
                c"Condition names.size() == values.size() failed. ".as_ptr(),
            );
        }
    }
    if vector_string::empty(values) {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let build_one = JoinAsKeyValueTuple_Lambda { names, values };
    {
        rt::temp!(t_2, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"(".as_ptr(), {
            JoinAsKeyValueTuple_Lambda::call(t_2.p(), &raw const build_one, 0);
            t_2.live()
        });
    }
    let _result = rt::guard(ret);
    let mut i: usize = 1;
    while i < vector_string::size(values) {
        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c", ".as_ptr());
        {
            rt::temp!(t_3, basic_string<i8>);
            JoinAsKeyValueTuple_Lambda::call(t_3.p(), &raw const build_one, i);
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_3.live());
        }
        i = i.wrapping_add(1);
    }
    <basic_string<i8>>::op_add_assign_i8_ptr(ret, c")".as_ptr());
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAsKeyValueTuple_Lambda {
    pub names: *const vector_const_i8_ptr,
    pub values: *const vector_string,
}

impl JoinAsKeyValueTuple_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, i: usize) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        *vector_const_i8_ptr::op_index_const((*this).names, i),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                c": ".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                t_1.live(),
                vector_string::op_index_const((*this).values, i),
            );
        }
    }
}

pub unsafe fn ConvertIdentifierNameToWords(ret: *mut basic_string<i8>, id_name: *const i8) {
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    let mut prev_char: i8 = 0;
    let mut p = id_name;
    while *p != 0 {
        // We don't care about the current locale as the input is
        // guaranteed to be a valid C++ identifier name.
        let starts_new_word =
            IsUpper(*p) || (!IsAlpha(prev_char) && IsLower(*p)) || (!IsDigit(prev_char) && IsDigit(*p));
        if IsAlNum(*p) {
            if starts_new_word && !<basic_string<i8>>::__Cr_empty_const_672c8(ret) {
                <basic_string<i8>>::op_add_assign(ret, b' ' as i8);
            }
            <basic_string<i8>>::op_add_assign(ret, ToLower(*p));
        }
        prev_char = *p;
        p = p.add(1);
    }
    core::mem::forget(_result);
}

/// This class reports Google Mock failures as Google Test failures.  A
/// user can define another class in a similar fashion if they intend to
/// use Google Mock with a testing framework other than Google Test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFailureReporter {
    pub base: FailureReporterInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFailureReporter_vtable {
    pub destroy: unsafe fn(*mut GoogleTestFailureReporter),
    pub delete: unsafe fn(*mut GoogleTestFailureReporter),
    pub ReportFailure: unsafe fn(
        *mut GoogleTestFailureReporter,
        FailureReporterInterface_FailureType,
        *const i8,
        i32,
        *const basic_string<i8>,
    ),
}

pub static GoogleTestFailureReporter_VTABLE: rt::Const<(rt::VTable<GoogleTestFailureReporter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFailureReporter_vtable {
            destroy: GoogleTestFailureReporter::dtor,
            delete: |p0| unsafe {
                GoogleTestFailureReporter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportFailure: GoogleTestFailureReporter::ReportFailure,
        },
    },));

impl GoogleTestFailureReporter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FailureReporterInterface::new() };
        this.base.vptr = &raw const GoogleTestFailureReporter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FailureReporterInterface::dtor(this as *mut FailureReporterInterface); }

    #[inline]
    pub unsafe fn ReportFailure(
        this: *mut Self,
        type_: FailureReporterInterface_FailureType,
        file: *const i8,
        line: i32,
        message: *const basic_string<i8>,
    ) {
        {
            rt::temp!(t_1, Message);
            rt::temp!(t_3, AssertHelper);
            Message::ctor(t_1.p());
            let a_2 = t_1.live() as *const Message;
            AssertHelper::ctor(
                t_3.p(),
                if type_ == FailureReporterInterface::kFatal {
                    TestPartResult::kFatalFailure
                } else {
                    TestPartResult::kNonFatalFailure
                },
                file,
                line,
                <basic_string<i8>>::__Cr_c_str_const_e0295(message),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
        if type_ == FailureReporterInterface::kFatal {
            Abort();
        }
    }
}

pub unsafe fn GetFailureReporter() -> *mut FailureReporterInterface {
    // Points to the global failure reporter used by Google Mock.  gcc
    // guarantees that the following use of failure_reporter is
    // thread-safe.  We may need to add additional synchronization to
    // protect failure_reporter if we port Google Mock to other
    // compilers.
    if GetFailureReporter_failure_reporter_guard.begin() {
        *GetFailureReporter_failure_reporter.start() = rt::new_at(
            rt::operator_new(size_of::<GoogleTestFailureReporter>()) as *mut GoogleTestFailureReporter,
            GoogleTestFailureReporter::new(),
        ) as *mut FailureReporterInterface;
        GetFailureReporter_failure_reporter_guard.end();
    }
    *GetFailureReporter_failure_reporter.p()
}

/// Points to the global failure reporter used by Google Mock.  gcc
/// guarantees that the following use of failure_reporter is
/// thread-safe.  We may need to add additional synchronization to
/// protect failure_reporter if we port Google Mock to other
/// compilers.
pub static GetFailureReporter_failure_reporter: rt::Late<*mut FailureReporterInterface> = rt::Late::zeroed();

pub static GetFailureReporter_failure_reporter_guard: rt::StaticGuard = rt::StaticGuard::new();

/// Protects global resources (stdout in particular) used by Log().
pub static g_log_mutex: rt::Global<MutexBase> = rt::Global::zeroed();

pub unsafe fn LogIsVisible(severity: LogSeverity) -> bool {
    if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_gmock_verbose.p(), kInfoVerbosity.p() as *const i8) {
        // Always show the log if --gmock_verbose=info.
        true
    } else if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_gmock_verbose.p(), kErrorVerbosity.p() as *const i8) {
        // Always hide it if --gmock_verbose=error.
        false
    } else {
        // If --gmock_verbose is neither "info" nor "error", we treat it
        // as "warning" (its default value).
        severity == kWarning
    }
}

pub unsafe fn Log(severity: LogSeverity, message: *const basic_string<i8>, stack_frames_to_skip: i32) {
    if !LogIsVisible(severity) {
        return;
    }
    // Ensures that logs from different threads don't interleave.
    rt::local!(l, GTestMutexLock);
    GTestMutexLock::ctor(l, g_log_mutex.p());
    let _l = rt::guard(l);
    if severity == kWarning {
        // Prints a GMOCK WARNING marker to make the warnings easily searchable.
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"\nGMOCK WARNING:".as_ptr());
    }
    // Pre-pends a new-line to message if it doesn't start with one.
    if <basic_string<i8>>::__Cr_empty_const_672c8(message)
        || *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(message, 0) as u8 != b'\n'
    {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n".as_ptr());
    }
    op_shl_i8_char_traits_i8_allocator_i8(cout.p(), message);
    if stack_frames_to_skip >= 0 {
        // In opt mode, we have to be conservative and skip no stack frame.
        let actual_to_skip: i32 = 0;
        // Appends a new-line to message if it doesn't end with one.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(message)
            && *<basic_string<i8>>::rbegin_const(message).__Cr_op_deref_const_74643() as u8 != b'\n'
        {
            op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n".as_ptr());
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"Stack trace:\n".as_ptr()),
                {
                    GetCurrentOsStackTraceExceptTop(t_1.p(), actual_to_skip);
                    t_1.live()
                },
            );
        }
    }
    ostream::__Cr_op_shl_fn_54236(cout.p(), Some(flush_i8_char_traits_i8));
}

impl WithoutMatchers {
    pub unsafe fn Get() -> Self { rt::zeroed!(Self) }
}

pub unsafe fn IllegalDoDefault(file: *const i8, line: i32) {
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"You are using DoDefault() inside a composite action like DoAll() or WithArgs().  This is not supported for technical reasons.  Please instead spell out the default action, or assign the default action to an Action variable and use the variable in various places.".as_ptr(), rt::zeroed!(allocator<i8>));
        Assert(false, file, line, t_1.live());
    }
}

pub static kUnBase64: rt::Const<__Cr_array_b7f31<i8, 256>> = rt::Const::new(__Cr_array_b7f31::<i8, 256> { __elems_: rt::chars(b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA>A>A?456789:;<=AAAAAAA\0\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19AAAA?A\x1a\x1b\x1c\x1d\x1e\x1f !\"#$%&'()*+,-./0123AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA") });

pub unsafe fn Base64Unescape(encoded: *const basic_string<i8>, decoded: *mut basic_string<i8>) -> bool {
    <basic_string<i8>>::clear(decoded);
    let encoded_len = <basic_string<i8>>::__Cr_size_const_a6eef(encoded);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(
        decoded,
        3usize.wrapping_mul(encoded_len / 4).wrapping_add(encoded_len % 4),
    );
    let mut bit_pos: i32 = 0;
    let mut dst: i8 = 0;
    let mut begin_1 = <basic_string<i8>>::__Cr_begin_const_a7072(encoded);
    let end_1 = <basic_string<i8>>::__Cr_end_const_83253(encoded);
    while !__Cr_op_eq_T_T_1f82b::<i8>(begin_1, end_1) {
        'next: {
            let src = *begin_1.op_deref() as i32;
            if isspace(src) != 0 || src == b'=' as i32 {
                break 'next;
            }
            let src_bin = *__Cr_array_b7f31::<i8, 256>::op_index_const(kUnBase64.p(), src as usize);
            if src_bin >= 64 {
                <basic_string<i8>>::clear(decoded);
                return false;
            }
            if bit_pos == 0 {
                dst |= src_bin << 2;
                bit_pos = 6;
            } else {
                dst |= (src_bin as i32).wrapping_shr(bit_pos.wrapping_sub(2) as u32) as i8;
                <basic_string<i8>>::push_back(decoded, dst);
                dst = (src_bin as i32).wrapping_shl(10i32.wrapping_sub(bit_pos) as u32) as i8;
                bit_pos = bit_pos.wrapping_add(6) % 8;
            }
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    true
}
