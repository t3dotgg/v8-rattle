// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/code-tracer.h

use crate::imports::stdout;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::span::span_i8;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::strings::{SNPrintF, StrNCpy};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_StdoutStream, optional_OFStream, optional_StdoutStream,
};
use crate::src::copies::lib::array::array_i8_128;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::WriteChars;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracer {
    pub mutex_: Mutex,
    pub filename_: array_i8_128,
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
                span_i8::new_i8_128(&raw mut (*this).filename_),
                (*v8_flags.p()).redirect_code_traces_to.to_i8_ptr(),
                checked_cast_u32_CheckOnFailure_usize(array_i8_128::size(&raw const (*this).filename_)),
            );
        } else if isolate_id >= 0 {
            SNPrintF(
                span_i8::new_i8_128(&raw mut (*this).filename_),
                c"code-%d-%d.asm".as_ptr(),
                rt::va!(OS::GetCurrentProcessId(), isolate_id),
            );
        } else {
            SNPrintF(
                span_i8::new_i8_128(&raw mut (*this).filename_),
                c"code-%d.asm".as_ptr(),
                rt::va!(OS::GetCurrentProcessId()),
            );
        }
        WriteChars(array_i8_128::data(&raw mut (*this).filename_), rt::EMPTY.as_ptr(), 0, false);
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
    // Exactly one of these two will be initialized.
    pub stdout_stream_: optional_StdoutStream,
    pub file_stream_: optional_OFStream,
}

impl rt::Destroy for CodeTracer_StreamScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeTracer_StreamScope) { CodeTracer_StreamScope::dtor(this) }
}

impl CodeTracer_StreamScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_OFStream::dtor(&raw mut (*this).file_stream_);
        optional_StdoutStream::dtor(&raw mut (*this).stdout_stream_);
        CodeTracer_Scope::dtor(this as *mut CodeTracer_Scope);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, tracer: *mut CodeTracer) {
        *(this as *mut CodeTracer_Scope) = CodeTracer_Scope::new(tracer);
        optional_StdoutStream::ctor(&raw mut (*this).stdout_stream_);
        optional_OFStream::ctor(&raw mut (*this).file_stream_);
        let mut file = CodeTracer_Scope::file(this as *const CodeTracer_Scope);
        if file == *stdout.p() {
            optional_StdoutStream::emplace_0(&raw mut (*this).stdout_stream_);
        } else {
            optional_OFStream::emplace__IO_FILE_ptr_ref_0(&raw mut (*this).file_stream_, &raw mut file);
        }
    }

    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut ostream {
        if __optional_storage_base_StdoutStream::has_value(&raw const (*this).stdout_stream_.base.base.base.base.base) {
            return optional_StdoutStream::value(&raw mut (*this).stdout_stream_) as *mut ostream;
        }
        optional_OFStream::value(&raw mut (*this).file_stream_) as *mut ostream
    }
}

impl CodeTracer {
    #[inline]
    pub unsafe fn OpenFile(this: *mut Self) {
        if !Self::ShouldRedirect() {
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if (*this).file_.is_null() {
            (*this).file_ = OS::FOpen(array_i8_128::data(&raw mut (*this).filename_), c"ab".as_ptr());
            rt::check!(!(*this).file_.is_null(), V8_Fatal, c"could not open file. If on Android, try passing --redirect-code-traces-to=/sdcard/Download/<file-name>");
        }
        (*this).scope_depth_ = (*this).scope_depth_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn CloseFile(this: *mut Self) {
        if !Self::ShouldRedirect() {
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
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
