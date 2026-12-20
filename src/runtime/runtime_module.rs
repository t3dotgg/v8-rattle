// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-module.cc

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::src::common::globals::ArgumentsType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn runtime_dynamic_import_call(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_dynamic_import_call_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_dynamic_import_call_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let specifier = args.at::<Object>(1);
    let phase = ModuleImportPhase::module_import_phase(args.smi_value_at(2));
    let mut import_options = MaybeDirectHandle::<Object>::new();
    if args.length() == 4 {
        import_options = MaybeDirectHandle::<Object>::from_handle::<Object>(args.at::<Object>(3));
    }
    let referrer_script = DirectHandle::<Script>::with_object(
        Script::get_eval_origin(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            ))
            .arrow(),
        ),
        isolate,
    );
    let mut result = DirectHandle::<JSPromise>::new();
    if !Isolate::run_host_import_module_dynamically_callback(
        isolate,
        MaybeDirectHandle::<Script>::from_direct_handle(referrer_script),
        specifier,
        phase,
        import_options,
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_get_module_namespace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_module_namespace_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_module_namespace_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module_request = args.smi_value_at(0);
    let module =
        DirectHandle::<SourceTextModule>::with_object(Context::module(Isolate::context(isolate).arrow()), isolate);
    TaggedObject::from_tagged_impl(
        SourceTextModule::get_module_namespace(isolate, module, module_request).deref().base.base,
    )
}

pub unsafe fn runtime_get_import_meta_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_import_meta_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_import_meta_object_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module =
        DirectHandle::<SourceTextModule>::with_object(Context::module(Isolate::context(isolate).arrow()), isolate);
    let mut result = Handle::<JSObject>::new();
    if !SourceTextModule::get_import_meta(isolate, module).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_get_module_namespace_export(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_get_module_namespace_export_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_module_namespace_export_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let module_namespace = DirectHandle::<JSModuleNamespace>::from_handle(args.at::<JSModuleNamespace>(0));
    let name = args.at::<String>(1);
    if !JSModuleNamespace::has_export(
        module_namespace.arrow().arrow().arrow(),
        isolate,
        DirectHandle::<String>::from_handle(name),
    ) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::NotDefined,
                    name,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    return_result_or_failure!(
        JSModuleNamespace::get_export(
            module_namespace.arrow().arrow().arrow(),
            isolate,
            DirectHandle::<String>::from_handle(name)
        ),
        isolate
    );
}
