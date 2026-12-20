// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-module.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn CallAsyncModuleFulfilled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallAsyncModuleFulfilled(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallAsyncModuleFulfilled(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let module = Handle::<SourceTextModule>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModule>(
            Context::GetNoCell(Isolate::context(isolate).op_arrow(), SourceTextModule::kModule as i32),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if SourceTextModule::AsyncModuleExecutionFulfilled(isolate, module).v8_IsNothing_const_179c1() {
        // The evaluation of async module can not throwing a JavaScript observable
        // exception.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn CallAsyncModuleRejected(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallAsyncModuleRejected(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallAsyncModuleRejected(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModule>(
            Context::GetNoCell(Isolate::context(isolate).op_arrow(), SourceTextModule::kModule as i32),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Arguments should be an exception object, with receiver.
    let exception = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    SourceTextModule::AsyncModuleExecutionRejected(isolate, module, exception);
    if Isolate::has_exception(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}
