// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-module.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::message_template::message_template;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_DynamicImportCall(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DynamicImportCall(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DynamicImportCall(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let specifier = args.at::<Object>(1);
    let phase = args.smi_value_at(2);
    let mut import_options = MaybeDirectHandle::<Object>::new();
    if args.length() == 4 {
        import_options = MaybeDirectHandle::<Object>::new_T_263::<Object>(args.at::<Object>(3));
    }
    let referrer_script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        Script::GetEvalOrigin(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    let mut result__ = DirectHandle::<JSPromise>::new();
    let isolate__ = isolate;
    if !Isolate::RunHostImportModuleDynamicallyCallback(
        isolate,
        MaybeDirectHandle::<Script>::new_T_259::<Script>(referrer_script),
        specifier,
        phase,
        import_options,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_GetModuleNamespace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetModuleNamespace(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetModuleNamespace(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module_request = args.smi_value_at(0);
    let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
        Context::module(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        SourceTextModule::GetModuleNamespace(isolate, module, module_request).internal_op_deref_const_6bcd5().base.base,
    )
}

pub unsafe fn Runtime_GetImportMetaObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetImportMetaObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetImportMetaObject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
        Context::module(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    let mut result__ = Handle::<JSObject>::new();
    let isolate__ = isolate;
    if !SourceTextModule::GetImportMeta(isolate, module).internal_To_T_const_80_722a3(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_GetModuleNamespaceExport(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetModuleNamespaceExport(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetModuleNamespaceExport(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module_namespace = DirectHandle::<JSModuleNamespace>::internal_new_T_674_f08ef(args.at::<JSModuleNamespace>(0));
    let name = args.at::<String_>(1);
    if !JSModuleNamespace::HasExport(
        module_namespace.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
    ) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate__),
                    message_template::kNotDefined,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle::<Object>::new();
    let isolate___2 = isolate;
    if !JSModuleNamespace::GetExport(
        module_namespace.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.internal_op_deref_const_1a7e3()
}
