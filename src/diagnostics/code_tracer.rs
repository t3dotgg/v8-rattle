// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/code-tracer.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::stdout;
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_OFStream_0, __optional_move_base_StdoutStream_0,
    __optional_storage_base_StdoutStream,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::{SNPrintF, StrNCpy};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::WriteChars;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracer {
    pub mutex_: Mutex,
    pub filename_: __Cr_array_b7f31<i8, 128>,
    pub file_: *mut _IO_FILE,
    pub scope_depth_: i32,
}

impl CodeTracer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).mutex_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate_id: i32) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).file_ = std::ptr::null_mut::<_IO_FILE>();
        (*this).scope_depth_ = 0;
        if !Self::ShouldRedirect() {
            (*this).file_ = *stdout.p();
            return;
        }
        if !(*v8_flags.p()).redirect_code_traces_to.to_i8_ptr().is_null() {
            StrNCpy(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<128>(&raw mut (*this).filename_),
                (*v8_flags.p()).redirect_code_traces_to.to_i8_ptr(),
                checked_cast_u32_CheckOnFailure_usize(__Cr_array_b7f31::<i8, 128>::__Cr_size_const_4e757(
                    &raw const (*this).filename_,
                )),
            );
        } else if isolate_id >= 0 {
            SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<128>(&raw mut (*this).filename_),
                c"code-%d-%d.asm".as_ptr(),
                rt::va!(OS::GetCurrentProcessId(), isolate_id),
            );
        } else {
            SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<128>(&raw mut (*this).filename_),
                c"code-%d.asm".as_ptr(),
                rt::va!(OS::GetCurrentProcessId()),
            );
        }
        WriteChars(__Cr_array_b7f31::<i8, 128>::data(&raw mut (*this).filename_), rt::EMPTY.as_ptr(), 0, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracer_Scope {
    pub tracer_: *mut CodeTracer,
}

impl rt::Destroy for CodeTracer_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeTracer_Scope) { CodeTracer_Scope::dtor(this) }
}

impl CodeTracer_Scope {
    #[inline]
    pub unsafe fn new(tracer: *mut CodeTracer) -> Self {
        let this = Self { tracer_: tracer };
        CodeTracer::OpenFile(tracer);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeTracer::CloseFile((*this).tracer_); }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *mut _IO_FILE { CodeTracer::file((*this).tracer_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracer_StreamScope {
    pub base: CodeTracer_Scope,
    /// Exactly one of these two will be initialized.
    pub stdout_stream_: __Cr_optional_695cf<StdoutStream, __optional_move_base_StdoutStream_0>,
    pub file_stream_: __Cr_optional_695cf<OFStream, __optional_move_base_OFStream_0>,
}

impl rt::Destroy for CodeTracer_StreamScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeTracer_StreamScope) { CodeTracer_StreamScope::dtor(this) }
}

impl CodeTracer_StreamScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<OFStream, __optional_move_base_OFStream_0>::__Cr_dtor_f8c1f(
            &raw mut (*this).file_stream_,
        );
        __Cr_optional_695cf::<StdoutStream, __optional_move_base_StdoutStream_0>::__Cr_dtor_b1d4e(
            &raw mut (*this).stdout_stream_,
        );
        CodeTracer_Scope::dtor(this as *mut CodeTracer_Scope);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, tracer: *mut CodeTracer) {
        *(this as *mut CodeTracer_Scope) = CodeTracer_Scope::new(tracer);
        __Cr_optional_695cf::<StdoutStream, __optional_move_base_StdoutStream_0>::ctor(&raw mut (*this).stdout_stream_);
        __Cr_optional_695cf::<OFStream, __optional_move_base_OFStream_0>::ctor(&raw mut (*this).file_stream_);
        let mut file = CodeTracer_Scope::file(this as *const CodeTracer_Scope);
        if file == *stdout.p() {
            __Cr_optional_695cf::<StdoutStream, __optional_move_base_StdoutStream_0>::__Cr_emplace_0_467_6b1a2(
                &raw mut (*this).stdout_stream_,
            );
        } else {
            __Cr_optional_695cf::<OFStream, __optional_move_base_OFStream_0>::emplace__IO_FILE_ptr_ref_0(
                &raw mut (*this).file_stream_,
                &raw mut file,
            );
        }
    }

    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut ostream {
        if __optional_storage_base_StdoutStream::__Cr_has_value_const_c7ad7(
            &raw const (*this).stdout_stream_.base.base.base.base.base,
        ) {
            return __Cr_optional_695cf::<StdoutStream, __optional_move_base_StdoutStream_0>::__Cr_value_cbd4b(
                &raw mut (*this).stdout_stream_,
            ) as *mut ostream;
        }
        __Cr_optional_695cf::<OFStream, __optional_move_base_OFStream_0>::__Cr_value_cbd4b(
            &raw mut (*this).file_stream_,
        ) as *mut ostream
    }
}

impl CodeTracer {
    #[inline]
    pub unsafe fn OpenFile(this: *mut Self) {
        if !Self::ShouldRedirect() {
            return;
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).file_.is_null() {
            (*this).file_ = OS::FOpen(__Cr_array_b7f31::<i8, 128>::data(&raw mut (*this).filename_), c"ab".as_ptr());
            rt::check!(!(*this).file_.is_null(), V8_Fatal, c"could not open file. If on Android, try passing --redirect-code-traces-to=/sdcard/Download/<file-name>");
        }
        (*this).scope_depth_ = (*this).scope_depth_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn CloseFile(this: *mut Self) {
        if !Self::ShouldRedirect() {
            return;
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).scope_depth_ = (*this).scope_depth_.wrapping_sub(1);
        if (*this).scope_depth_ == 0 {
            Fclose((*this).file_);
            (*this).file_ = std::ptr::null_mut::<_IO_FILE>();
        }
    }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *mut _IO_FILE { (*this).file_ }

    #[inline]
    pub unsafe fn ShouldRedirect() -> bool { (*v8_flags.p()).redirect_code_traces.to_bool() }
}
