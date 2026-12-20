// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-module.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    pub unsafe fn CallAsyncModuleFulfilled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_async_module_fulfilled(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_async_module_fulfilled(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let module = Handle::with_object(
        cast::<SourceTextModule, Object, _, Tagged<SourceTextModule>>(Context::get_no_cell(
            Isolate::context(isolate).arrow(),
            SourceTextModule::MODULE as i32,
        )),
        isolate,
    );
    if SourceTextModule::async_module_execution_fulfilled(isolate, module).is_nothing() {
        // The evaluation of async module can not throwing a JavaScript observable
        // exception.
        // DCHECK_IMPLIES(v8_flags.strict_termination_checks, isolate->is_execution_terminating());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn CallAsyncModuleRejected(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_async_module_rejected(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_async_module_rejected(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let module = DirectHandle::with_object(
        cast::<SourceTextModule, Object, _, Tagged<SourceTextModule>>(Context::get_no_cell(
            Isolate::context(isolate).arrow(),
            SourceTextModule::MODULE as i32,
        )),
        isolate,
    );
    // Arguments should be an exception object, with receiver.
    rt::dcheck!(args.length() == 2);
    let exception = DirectHandle::from_handle(args.at::<Object>(1));
    SourceTextModule::async_module_execution_rejected(isolate, module, exception);
    if Isolate::has_exception(isolate) {
        // DCHECK_IMPLIES(v8_flags.strict_termination_checks, isolate->is_execution_terminating());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
