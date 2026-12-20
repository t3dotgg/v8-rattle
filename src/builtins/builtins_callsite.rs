// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-callsite.cc

use std::ptr;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::optional::optional;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, ScopeType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, return_result_or_failure};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::call_site_info::{CallSiteInfo, serialize_call_site_info_should_throw};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{is_js_function, is_js_object, is_js_receiver};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn is_security_token_compatible(isolate: *mut Isolate, frame: DirectHandle<CallSiteInfo>) -> bool {
    let current_native_context = Isolate::raw_native_context(isolate);
    let is_compatible = move |obj: TaggedObject| -> bool {
        if !is_js_receiver(obj) {
            return true;
        }
        let mut maybe_creation_context =
            JSReceiver::get_creation_context(cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(obj).arrow());
        if maybe_creation_context.base.base.base.base.base.has_value() {
            let cc = *optional::value_mut(&raw mut maybe_creation_context);
            if !NativeContext::has_same_security_token_as(cc.arrow(), current_native_context) {
                return false;
            }
        } else {
            return false;
        }
        true
    };
    is_compatible(CallSiteInfo::function(frame.arrow().arrow().arrow()).base)
        && is_compatible(CallSiteInfo::receiver_or_instance(frame.arrow().arrow().arrow()).base)
}

pub unsafe fn positive_number_or_null(value: i32, isolate: *mut Isolate) -> TaggedObject {
    if value > 0 {
        return FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )
        .deref_2()
        .base;
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetColumnNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_column_number(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_column_number(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getColumnNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getColumnNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    positive_number_or_null(CallSiteInfo::get_column_number(DirectHandle::from_handle(frame)), isolate)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetEnclosingColumnNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_enclosing_column_number(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_enclosing_column_number(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingColumnNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingColumnNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    positive_number_or_null(CallSiteInfo::get_enclosing_column_number(DirectHandle::from_handle(frame)), isolate)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetEnclosingLineNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_enclosing_line_number(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_enclosing_line_number(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingLineNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingLineNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    positive_number_or_null(CallSiteInfo::get_enclosing_line_number(DirectHandle::from_handle(frame)), isolate)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetEvalOrigin(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_eval_origin(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_eval_origin(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEvalOrigin".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEvalOrigin".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    return_result_or_failure!(
        isolate,
        CallSiteInfo::get_eval_origin(DirectHandle::from_handle(frame)),
        PrimitiveHeapObject
    );
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetFileName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_file_name(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_file_name(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFileName".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFileName".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    CallSiteInfo::get_script_name(frame.arrow().arrow())
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetFunction(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_function(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_function(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let func_obj = CallSiteInfo::function(frame.arrow().arrow()).base;
    if CallSiteInfo::is_strict(frame.arrow().arrow())
        || (is_js_function(func_obj)
            && SharedFunctionInfo::is_toplevel(
                JSFunction::shared(cast::<JSFunction, Object, _, Tagged<JSFunction>>(func_obj).arrow()).arrow(),
            ))
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if is_js_receiver(func_obj) {
        // Get function's creation context. Return undefined if not available.
        let function_obj = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(func_obj);
        let mut maybe_creation_context = JSReceiver::get_creation_context(function_obj.arrow());
        if !maybe_creation_context.base.base.base.base.base.has_value() {
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        let creation_context = *optional::value_mut(&raw mut maybe_creation_context);
        let current_native_context = Isolate::raw_native_context(isolate);
        // ShadowRealms have a boundary: references to outside objects must not
        // exist in the ShadowRealm, and references to ShadowRealm objects must
        // not exist outside the ShadowRealm.
        if current_native_context.base.base.ne(creation_context.base.base)
            && (matches!(
                ScopeInfo::scope_type(Context::scope_info(current_native_context.arrow() as *const Context).arrow()),
                ScopeType::SHADOW_REALM_SCOPE
            ) || matches!(
                ScopeInfo::scope_type(Context::scope_info(creation_context.arrow() as *const Context).arrow()),
                ScopeType::SHADOW_REALM_SCOPE
            ))
        {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::CallSiteMethodCrossedShadowRealmBoundary,
                        FactoryBase::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            METHOD_NAME.p() as *const i8,
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                ptr::null_mut(),
                false,
            );
        }
    }
    Isolate::count_usage(isolate, UseCounterFeature::CallSiteAPIGetFunctionSloppyCall);
    CallSiteInfo::function(frame.arrow().arrow()).base
}

pub static METHOD_NAME: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"getFunction"));

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetFunctionName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_function_name(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_function_name(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFunctionName".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFunctionName".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    let func_obj = CallSiteInfo::function(frame.arrow().arrow()).base;
    if is_js_receiver(func_obj) {
        // Get function's creation context. Return null if not available.
        let function_obj = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(func_obj);
        let maybe_creation_context = JSReceiver::get_creation_context(function_obj.arrow());
        if !maybe_creation_context.base.base.base.base.base.has_value() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
        }
    }
    TaggedObject::from_tagged_impl(CallSiteInfo::get_function_name(DirectHandle::from_handle(frame)).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetLineNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_line_number(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_line_number(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getLineNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getLineNumber".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    positive_number_or_null(CallSiteInfo::get_line_number(DirectHandle::from_handle(frame)), isolate)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetMethodName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_method_name(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_method_name(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getMethodName".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getMethodName".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    CallSiteInfo::get_method_name(DirectHandle::from_handle(frame)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetPosition(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_position(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_position(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPosition".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPosition".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        Smi::from_int(CallSiteInfo::get_source_position(DirectHandle::from_handle(frame))).base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetPromiseIndex(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_promise_index(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_promise_index(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPromiseIndex".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPromiseIndex".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    if !CallSiteInfo::is_promise_all(frame.arrow().arrow())
        && !CallSiteInfo::is_promise_any(frame.arrow().arrow())
        && !CallSiteInfo::is_promise_all_settled(frame.arrow().arrow())
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        Smi::from_int(CallSiteInfo::get_source_position(DirectHandle::from_handle(frame))).base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetScriptHash(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_script_hash(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_script_hash(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptHash".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptHash".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(CallSiteInfo::get_script_hash(DirectHandle::from_handle(frame)).deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetScriptNameOrSourceURL(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_script_name_or_source_url(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_script_name_or_source_url(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptNameOrSourceUrl".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptNameOrSourceUrl".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    CallSiteInfo::get_script_name_or_source_url(frame.arrow().arrow())
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetThis(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_this(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_this(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_CALL_SITE_PROTOTYPE_GET_THIS_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        BUILTIN_IMPL_CALL_SITE_PROTOTYPE_GET_THIS_METHOD_NAME.p() as *const i8,
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if CallSiteInfo::is_strict(frame.arrow().arrow()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    Isolate::count_usage(isolate, UseCounterFeature::CallSiteAPIGetThisSloppyCall);
    let this_obj = CallSiteInfo::receiver_or_instance(frame.arrow().arrow()).base;
    if is_js_receiver(this_obj) {
        // Get receiver's creation context. Return undefined if not available.
        let receiver_obj = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(this_obj);
        let mut maybe_creation_context = JSReceiver::get_creation_context(receiver_obj.arrow());
        if !maybe_creation_context.base.base.base.base.base.has_value() {
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        let creation_context = *optional::value_mut(&raw mut maybe_creation_context);
        let current_native_context = Isolate::raw_native_context(isolate);
        // ShadowRealms have a boundary: references to outside objects must not
        // exist in the ShadowRealm, and references to ShadowRealm objects must
        // not exist outside the ShadowRealm.
        if current_native_context.base.base.ne(creation_context.base.base)
            && (matches!(
                ScopeInfo::scope_type(Context::scope_info(current_native_context.arrow() as *const Context).arrow()),
                ScopeType::SHADOW_REALM_SCOPE
            ) || matches!(
                ScopeInfo::scope_type(Context::scope_info(creation_context.arrow() as *const Context).arrow()),
                ScopeType::SHADOW_REALM_SCOPE
            ))
        {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::CallSiteMethodCrossedShadowRealmBoundary,
                        FactoryBase::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            BUILTIN_IMPL_CALL_SITE_PROTOTYPE_GET_THIS_METHOD_NAME.p() as *const i8,
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                ptr::null_mut(),
                false,
            );
        }
    }
    this_obj
}

pub static BUILTIN_IMPL_CALL_SITE_PROTOTYPE_GET_THIS_METHOD_NAME: rt::Const<[i8; 8]> =
    rt::Const::new(rt::chars(b"getThis"));

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetTypeName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_get_type_name(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_get_type_name(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getTypeName".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getTypeName".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    CallSiteInfo::get_type_name(DirectHandle::from_handle(frame)).deref_object()
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsAsync(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_is_async(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_is_async(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isAsync".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isAsync".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(CallSiteInfo::is_async(frame.arrow().arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_is_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_is_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isConstructor".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isConstructor".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(CallSiteInfo::is_constructor(frame.arrow().arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsEval(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_is_eval(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_is_eval(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isEval".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isEval".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(CallSiteInfo::is_eval(frame.arrow().arrow())).base.base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsNative(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_is_native(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_is_native(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isNative".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isNative".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(CallSiteInfo::is_native(frame.arrow().arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsPromiseAll(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_is_promise_all(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_is_promise_all(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isPromiseAll".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isPromiseAll".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(CallSiteInfo::is_promise_all(frame.arrow().arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsToplevel(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_is_toplevel(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_is_toplevel(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isToplevel".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isToplevel".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(CallSiteInfo::is_toplevel(frame.arrow().arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_call_site_prototype_to_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_call_site_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_object(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let receiver = cast::<JSObject, JSAny, _, Handle<JSObject>>(args.receiver());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_handle_js_object(receiver),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate
            )
                as *mut FactoryBase<Factory>)),
            LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
        )
    );
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::CallSiteMethod,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"toString".as_ptr(),
                        AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let frame = cast::<CallSiteInfo, Object, _, Handle<CallSiteInfo>>(LookupIterator::get_data_value(
        it,
        AllowAllocation::new(true),
    ));
    if !is_security_token_compatible(isolate, DirectHandle::from_handle(frame)) {
        return TaggedObject::from_tagged_impl(
            FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .deref()
                .base
                .base,
        );
    }
    return_result_or_failure!(
        isolate,
        serialize_call_site_info_should_throw(isolate, DirectHandle::from_handle(frame), ShouldThrow::ThrowOnError),
        String
    );
}
