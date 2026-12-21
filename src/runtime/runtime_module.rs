// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-module.cc

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure, throw_new_error_return_failure};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_dynamic_import_call(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_dynamic_import_call_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_dynamic_import_call_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(3, args.length());
    // DCHECK_GE(4, args.length());
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let specifier = args.at::<Object, Handle<Object>>(1);
    let phase = ModuleImportPhase::from_raw(args.smi_value_at(2));
    let mut import_options = MaybeDirectHandle::<Object>::new();
    if args.length() == 4 {
        import_options = MaybeDirectHandle::<Object>::from_handle::<Object, _>(args.at::<Object, Handle<Object>>(3));
    }
    let referrer_script = <DirectHandle<Script>>::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(function.shared().script()).get_eval_origin(),
        isolate,
    );
    let mut result = <DirectHandle<JSPromise>>::new();
    if !isolate
        .run_host_import_module_dynamically_callback(
            MaybeDirectHandle::from_direct_handle(referrer_script),
            specifier,
            phase,
            import_options,
        )
        .to(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_get_module_namespace(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_module_namespace_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_module_namespace_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let module_request = args.smi_value_at(0);
    let module = <DirectHandle<SourceTextModule>>::with_object(isolate.context().module(), isolate);
    TaggedObject::from_tagged_impl(
        SourceTextModule::get_module_namespace(isolate, module, module_request).deref().base.base,
    )
}

pub unsafe fn runtime_get_import_meta_object(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_import_meta_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_import_meta_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let module = <DirectHandle<SourceTextModule>>::with_object(isolate.context().module(), isolate);
    return_result_or_failure!(isolate, SourceTextModule::get_import_meta(isolate, module), JSObject);
}

pub unsafe fn runtime_get_module_namespace_export(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_module_namespace_export_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_module_namespace_export_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let module_namespace =
        <DirectHandle<JSModuleNamespace>>::from_handle(args.at::<JSModuleNamespace, Handle_2<JSModuleNamespace>>(0));
    let name = args.at::<String, Handle_2<String>>(1);
    if !module_namespace.has_export(isolate, DirectHandle::from_handle(name)) {
        throw_new_error_return_failure!(
            isolate,
            new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name)
        );
    }
    return_result_or_failure!(isolate, module_namespace.get_export(isolate, DirectHandle::from_handle(name)));
}
