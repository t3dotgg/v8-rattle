// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-module.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Object, DirectHandle_SourceTextModule, HandleScope, Handle_SourceTextModule,
};
use crate::src::objects::casting::Cast_SourceTextModule_Object_Tagged;
use crate::src::objects::contexts::Context;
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
    let module = Handle_SourceTextModule::new_Tagged_SourceTextModule(
        Cast_SourceTextModule_Object_Tagged(
            Context::GetNoCell(Isolate::context(isolate).op_arrow(), SourceTextModule::kModule as i32),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if SourceTextModule::AsyncModuleExecutionFulfilled(isolate, module).IsNothing() {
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
    let module = DirectHandle_SourceTextModule::new_Tagged_SourceTextModule(
        Cast_SourceTextModule_Object_Tagged(
            Context::GetNoCell(Isolate::context(isolate).op_arrow(), SourceTextModule::kModule as i32),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let exception = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
    SourceTextModule::AsyncModuleExecutionRejected(isolate, module, exception);
    if Isolate::has_exception(isolate) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}
