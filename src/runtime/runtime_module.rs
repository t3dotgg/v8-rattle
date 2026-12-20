// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-module.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::message_template::message_template;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSModuleNamespace, DirectHandle_JSPromise, DirectHandle_Object,
    DirectHandle_Script, DirectHandle_SourceTextModule, DirectHandle_String_, HandleScope, Handle_JSObject,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeDirectHandle_Script};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::Cast_Script_HeapObject_Tagged;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_DynamicImportCall(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DynamicImportCall(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DynamicImportCall(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let specifier = RuntimeArguments::at_Object(&raw const args, 1);
    let phase = RuntimeArguments::smi_value_at(&raw const args, 2);
    let mut import_options = MaybeDirectHandle_Object::new();
    if args.length() == 4 {
        import_options = MaybeDirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 3));
    }
    let referrer_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Script::GetEvalOrigin(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    let mut result__ = DirectHandle_JSPromise::new();
    let isolate__ = isolate;
    if !Isolate::RunHostImportModuleDynamicallyCallback(
        isolate,
        MaybeDirectHandle_Script::new_Script_DirectHandle_Script(referrer_script),
        specifier,
        phase,
        import_options,
    )
    .To_JSPromise(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_GetModuleNamespace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetModuleNamespace(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetModuleNamespace(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module_request = RuntimeArguments::smi_value_at(&raw const args, 0);
    let module = DirectHandle_SourceTextModule::new_Tagged_SourceTextModule(
        Context::module(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        SourceTextModule::GetModuleNamespace(isolate, module, module_request).op_deref().base.base,
    )
}

pub unsafe fn Runtime_GetImportMetaObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetImportMetaObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetImportMetaObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module = DirectHandle_SourceTextModule::new_Tagged_SourceTextModule(
        Context::module(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    let mut result__ = Handle_JSObject::new();
    let isolate__ = isolate;
    if !SourceTextModule::GetImportMeta(isolate, module).To_JSObject(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_GetModuleNamespaceExport(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetModuleNamespaceExport(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetModuleNamespaceExport(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module_namespace = DirectHandle_JSModuleNamespace::new_JSModuleNamespace(
        RuntimeArguments::at_JSModuleNamespace(&raw const args, 0),
    );
    let name = RuntimeArguments::at_String_(&raw const args, 1);
    if !JSModuleNamespace::HasExport(
        module_namespace.op_arrow().op_arrow().op_arrow(),
        isolate,
        DirectHandle_String_::new_String_(name),
    ) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kNotDefined,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !JSModuleNamespace::GetExport(
        module_namespace.op_arrow().op_arrow().op_arrow(),
        isolate,
        DirectHandle_String_::new_String_(name),
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}
