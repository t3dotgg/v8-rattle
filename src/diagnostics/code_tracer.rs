// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/code-tracer.h

use crate::imports::stdout;
use crate::lib::array::array;
use crate::lib::optional::{OptionalOFStream, OptionalStdoutStream, __optional_destruct_base, __optional_storage_base};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::logging::check_with_msg;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::strings::{snprintf, str_n_cpy};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::write_chars;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracer {
    pub mutex: Mutex,
    pub filename: array<i8, 128>,
    pub file: Ptr<IOFILE>,
    pub scope_depth: i32,
}

impl CodeTracer {
    #[inline]
    pub unsafe fn destroy(&self) { self.mutex.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeTracerScope {
    pub tracer: Ptr<CodeTracer>,
}

impl CodeTracerScope {
    #[inline]
    pub unsafe fn new(tracer: Ptr<CodeTracer>) -> Self {
        let this = Self { tracer };
        tracer.open_file();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.tracer.close_file(); }

    #[inline]
    pub unsafe fn file(&self) -> Ptr<IOFILE> { self.tracer.file() }
}

impl rt::Destroy for CodeTracerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeTracerScope) { CodeTracerScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamScope {
    pub base: CodeTracerScope,
    /// Exactly one of these two will be initialized.
    pub stdout_stream: OptionalStdoutStream,
    pub file_stream: OptionalOFStream,
}

rt::derives!(StreamScope, base: CodeTracerScope);

impl StreamScope {
    #[inline]
    pub unsafe fn construct(&self, tracer: Ptr<CodeTracer>) {
        *self.p().cast::<CodeTracerScope>().m() = CodeTracerScope::new(tracer);
        self.stdout_stream.construct();
        self.file_stream.construct();
        let mut file = self.file();
        if file == *stdout.p() {
            self.stdout_stream.emplace();
        } else {
            self.file_stream.emplace_with_arg_3::<IOFILE, Ptr<IOFILE>>(file.p());
        }
    }

    #[inline]
    pub unsafe fn stream(&self) -> Ptr<ostream> {
        if __optional_storage_base::<StdoutStream, __optional_destruct_base<StdoutStream>>::has_value(
            &self.stdout_stream.base,
        ) {
            return self.stdout_stream.value_mut_2().cast();
        }
        self.file_stream.value_mut_2().cast()
    }
}

impl rt::Destroy for StreamScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamScope) { StreamScope::destroy(&*this) }
}

impl CodeTracer {
    #[inline]
    pub unsafe fn construct(&self, isolate_id: i32) {
        self.mutex.construct();
        self.m().file = Ptr::null();
        self.m().scope_depth = 0;
        if !Self::should_redirect() {
            self.m().file = *stdout.p();
            return;
        }
        if !V8_FLAGS.redirect_code_traces_to.to_value().is_null() {
            str_n_cpy(
                span::from_array_mut(self.filename.p()),
                V8_FLAGS.redirect_code_traces_to.to_value(),
                checked_cast_u32_usize(self.filename.size_2()),
            );
        } else if isolate_id >= 0 {
            snprintf(
                span::from_array_mut(self.filename.p()),
                c"code-%d-%d.asm".p(),
                rt::va!(OS::get_current_process_id(), isolate_id),
            );
        } else {
            snprintf(
                span::from_array_mut(self.filename.p()),
                c"code-%d.asm".p(),
                rt::va!(OS::get_current_process_id()),
            );
        }
        write_chars(self.filename.data_mut(), Ptr::new(rt::EMPTY.as_ptr()), 0, false);
    }
}

impl StreamScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.file_stream.destroy();
        self.stdout_stream.destroy();
        CodeTracerScope::destroy(self);
    }
}

impl CodeTracer {
    #[inline]
    pub unsafe fn open_file(&self) {
        if !Self::should_redirect() {
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.file.is_null() {
            self.m().file = OS::f_open(self.filename.data_mut(), c"ab".p());
            check_with_msg!(!self.file.is_null(), c"could not open file. If on Android, try passing --redirect-code-traces-to=/sdcard/Download/<file-name>");
        }
        self.m().scope_depth = self.scope_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn close_file(&self) {
        if !Self::should_redirect() {
            return;
        }
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().scope_depth = self.scope_depth.wrapping_sub(1);
        if self.scope_depth == 0 {
            rt::dcheck!(!self.file.is_null());
            fclose(self.file);
            self.m().file = Ptr::null();
        }
    }

    #[inline]
    pub unsafe fn file(&self) -> Ptr<IOFILE> { self.file }

    #[inline]
    pub unsafe fn should_redirect() -> bool { V8_FLAGS.redirect_code_traces.to_value() }
}
