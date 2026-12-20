// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/code-tracer.h

use crate::imports::stdout;
use crate::lib::array::array;
use crate::lib::optional::{
    OptionalMoveBaseOFStream, OptionalMoveBaseStdoutStream, OptionalStorageBaseStdoutStream, optional_2,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::span::span;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::Destroy;
use crate::src::base::logging::check_with_msg;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::{sn_print_f, str_n_cpy};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::write_chars;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracer {
    pub mutex: Mutex,
    pub filename: array<i8, 128>,
    pub file: *mut IOFILE,
    pub scope_depth: i32,
}

impl CodeTracer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).mutex); }
}

impl Destroy for CodeTracer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CodeTracer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracerScope {
    pub tracer: *mut CodeTracer,
}

impl CodeTracerScope {
    #[inline]
    pub unsafe fn new(tracer: *mut CodeTracer) -> Self {
        let this = Self { tracer };
        CodeTracer::open_file(tracer);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeTracer::close_file((*this).tracer); }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *mut IOFILE { CodeTracer::file((*this).tracer) }
}

impl rt::Destroy for CodeTracerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeTracerScope) { CodeTracerScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamScope {
    pub base: CodeTracerScope,
    /// Exactly one of these two will be initialized.
    pub stdout_stream: optional_2<StdoutStream, OptionalMoveBaseStdoutStream>,
    pub file_stream: optional_2<OFStream, OptionalMoveBaseOFStream>,
}

impl StreamScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tracer: *mut CodeTracer) {
        *(this as *mut CodeTracerScope) = CodeTracerScope::new(tracer);
        optional_2::<StdoutStream, OptionalMoveBaseStdoutStream>::construct(&raw mut (*this).stdout_stream);
        optional_2::<OFStream, OptionalMoveBaseOFStream>::construct(&raw mut (*this).file_stream);
        let mut file = CodeTracerScope::file(this as *const CodeTracerScope);
        if file == *stdout.p() {
            optional_2::<StdoutStream, OptionalMoveBaseStdoutStream>::emplace_0_stdout_stream(
                &raw mut (*this).stdout_stream,
            );
        } else {
            optional_2::<OFStream, OptionalMoveBaseOFStream>::emplace_io_file(
                &raw mut (*this).file_stream,
                &raw mut file,
            );
        }
    }

    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut basic_ostream {
        if OptionalStorageBaseStdoutStream::has_value_2(&raw const (*this).stdout_stream.base.base.base.base.base) {
            return optional_2::<StdoutStream, OptionalMoveBaseStdoutStream>::value_mut_2(&raw mut (*this).stdout_stream)
                as *mut basic_ostream;
        }
        optional_2::<OFStream, OptionalMoveBaseOFStream>::value_mut_2(&raw mut (*this).file_stream)
            as *mut basic_ostream
    }
}

impl rt::Destroy for StreamScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamScope) { StreamScope::destroy(this) }
}

impl CodeTracer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate_id: i32) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).file = std::ptr::null_mut::<IOFILE>();
        (*this).scope_depth = 0;
        if !Self::should_redirect() {
            (*this).file = *stdout.p();
            return;
        }
        if !(*V8_FLAGS.p()).redirect_code_traces_to.to_str().is_null() {
            str_n_cpy(
                <span<i8>>::from_array::<array<i8, 128>, 128>(&raw mut (*this).filename),
                (*V8_FLAGS.p()).redirect_code_traces_to.to_str(),
                checked_cast_u32_usize(array::<i8, 128>::size_2(&raw const (*this).filename)),
            );
        } else if isolate_id >= 0 {
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 128>, 128>(&raw mut (*this).filename),
                c"code-%d-%d.asm".as_ptr(),
                rt::va!(OS::get_current_process_id(), isolate_id),
            );
        } else {
            sn_print_f(
                <span<i8>>::from_array::<array<i8, 128>, 128>(&raw mut (*this).filename),
                c"code-%d.asm".as_ptr(),
                rt::va!(OS::get_current_process_id()),
            );
        }
        write_chars(array::<i8, 128>::data(&raw mut (*this).filename), rt::EMPTY.as_ptr(), 0, false);
    }
}

impl StreamScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<OFStream, OptionalMoveBaseOFStream>::destroy(&raw mut (*this).file_stream);
        optional_2::<StdoutStream, OptionalMoveBaseStdoutStream>::destroy(&raw mut (*this).stdout_stream);
        CodeTracerScope::destroy(this as *mut CodeTracerScope);
    }
}

impl CodeTracer {
    #[inline]
    pub unsafe fn open_file(this: *mut Self) {
        if !Self::should_redirect() {
            return;
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if (*this).file.is_null() {
            (*this).file = OS::f_open(array::<i8, 128>::data(&raw mut (*this).filename), c"ab".as_ptr());
            check_with_msg!(!(*this).file.is_null(), c"could not open file. If on Android, try passing --redirect-code-traces-to=/sdcard/Download/<file-name>");
        }
        (*this).scope_depth = (*this).scope_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn close_file(this: *mut Self) {
        if !Self::should_redirect() {
            return;
        }
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).scope_depth = (*this).scope_depth.wrapping_sub(1);
        if (*this).scope_depth == 0 {
            fclose((*this).file);
            (*this).file = std::ptr::null_mut::<IOFILE>();
        }
    }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *mut IOFILE { (*this).file }

    #[inline]
    pub unsafe fn should_redirect() -> bool { (*V8_FLAGS.p()).redirect_code_traces.to_bool() }
}
