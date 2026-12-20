// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-callsite.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{SHADOW_REALM_SCOPE, allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_CallSiteInfo, DirectHandle_JSAny, DirectHandle_Name, DirectHandle_PrimitiveHeapObject,
    DirectHandle_String_, HandleScope,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::call_site_info::{CallSiteInfo, SerializeCallSiteInfo};
use crate::src::objects::casting::{
    Cast_CallSiteInfo_Object_Handle, Cast_JSFunction_Object_Tagged, Cast_JSObject_JSAny_Handle,
    Cast_JSReceiver_Object_Tagged,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{IsJSFunction, IsJSObject, IsJSReceiver};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_NativeContext, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn IsSecurityTokenCompatible(isolate: *mut Isolate, frame: DirectHandle_CallSiteInfo) -> bool {
    let mut current_native_context = Isolate::raw_native_context(isolate);
    let is_compatible = IsSecurityTokenCompatible_Lambda { current_native_context: &raw mut current_native_context };
    IsSecurityTokenCompatible_Lambda::call(
        &raw const is_compatible,
        CallSiteInfo::function(frame.op_arrow().op_arrow().op_arrow()).base,
    ) && IsSecurityTokenCompatible_Lambda::call(
        &raw const is_compatible,
        CallSiteInfo::receiver_or_instance(frame.op_arrow().op_arrow().op_arrow()).base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSecurityTokenCompatible_Lambda {
    pub current_native_context: *mut Tagged_NativeContext,
}

impl IsSecurityTokenCompatible_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Tagged_Object) -> bool {
        if !IsJSReceiver(obj) {
            return true;
        }
        let mut maybe_creation_context = JSReceiver::GetCreationContext(
            Cast_JSReceiver_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        if maybe_creation_context.base.base.base.base.base.has_value() {
            let cc = *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_creation_context);
            if !NativeContext::HasSameSecurityTokenAs(cc.op_arrow(), *(*this).current_native_context) {
                return false;
            }
        } else {
            return false;
        }
        true
    }
}

pub unsafe fn PositiveNumberOrNull(value: i32, isolate: *mut Isolate) -> Tagged_Object {
    if value > 0 {
        return FactoryBase_Factory::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, value)
            .op_deref()
            .base;
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetColumnNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetColumnNumber(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetColumnNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(CallSiteInfo::GetColumnNumber(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)), isolate)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetEnclosingColumnNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetEnclosingColumnNumber(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetEnclosingColumnNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getEnclosingColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getEnclosingColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(
        CallSiteInfo::GetEnclosingColumnNumber(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)),
        isolate,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetEnclosingLineNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetEnclosingLineNumber(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetEnclosingLineNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getEnclosingLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getEnclosingLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(
        CallSiteInfo::GetEnclosingLineNumber(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)),
        isolate,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetEvalOrigin(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetEvalOrigin(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetEvalOrigin(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getEvalOrigin".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getEvalOrigin".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    let mut result__ = DirectHandle_PrimitiveHeapObject::new();
    let isolate___3 = isolate;
    if !CallSiteInfo::GetEvalOrigin(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame))
        .To_PrimitiveHeapObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetFileName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetFileName(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetFileName(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getFileName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getFileName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetScriptName(frame.op_arrow().op_arrow())
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetFunction(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetFunction(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetFunction(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_CallSitePrototypeGetFunction_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_CallSitePrototypeGetFunction_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let func_obj = CallSiteInfo::function(frame.op_arrow().op_arrow()).base;
    if CallSiteInfo::IsStrict(frame.op_arrow().op_arrow())
        || (IsJSFunction(func_obj)
            && SharedFunctionInfo::is_toplevel(
                JSFunction::shared(
                    Cast_JSFunction_Object_Tagged(func_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .op_arrow(),
            ))
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if IsJSReceiver(func_obj) {
        // Get function's creation context. Return undefined if not available.
        let function_obj = Cast_JSReceiver_Object_Tagged(func_obj, SourceLocation::CurrentIfDebug());
        let mut maybe_creation_context = JSReceiver::GetCreationContext(function_obj.op_arrow());
        if !maybe_creation_context.base.base.base.base.base.has_value() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        let creation_context = *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_creation_context);
        let current_native_context = Isolate::raw_native_context(isolate);
        if current_native_context.base.base.op_ne_1_usize(creation_context.base.base)
            && (ScopeInfo::scope_type(
                Context::scope_info(current_native_context.op_arrow() as *const Context).op_arrow(),
            ) == SHADOW_REALM_SCOPE
                || ScopeInfo::scope_type(Context::scope_info(creation_context.op_arrow() as *const Context).op_arrow())
                    == SHADOW_REALM_SCOPE)
        {
            let isolate___3 = isolate;
            return Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kCallSiteMethodCrossedShadowRealmBoundary,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            Builtin_Impl_CallSitePrototypeGetFunction_method_name.p() as *const i8,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kCallSiteAPIGetFunctionSloppyCall);
    CallSiteInfo::function(frame.op_arrow().op_arrow()).base
}

pub static Builtin_Impl_CallSitePrototypeGetFunction_method_name: rt::Const<[i8; 12]> =
    rt::Const::new(rt::chars(b"getFunction"));

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetFunctionName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetFunctionName(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetFunctionName(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getFunctionName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getFunctionName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    let func_obj = CallSiteInfo::function(frame.op_arrow().op_arrow()).base;
    if IsJSReceiver(func_obj) {
        // Get function's creation context. Return null if not available.
        let function_obj = Cast_JSReceiver_Object_Tagged(func_obj, SourceLocation::CurrentIfDebug());
        let maybe_creation_context = JSReceiver::GetCreationContext(function_obj.op_arrow());
        if !maybe_creation_context.base.base.base.base.base.has_value() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        CallSiteInfo::GetFunctionName(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)).op_deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetLineNumber(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetLineNumber(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetLineNumber(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(CallSiteInfo::GetLineNumber(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)), isolate)
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetMethodName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetMethodName(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetMethodName(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getMethodName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getMethodName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetMethodName(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetPosition(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetPosition(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetPosition(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getPosition".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getPosition".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(CallSiteInfo::GetSourcePosition(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame))).base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetPromiseIndex(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetPromiseIndex(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetPromiseIndex(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getPromiseIndex".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getPromiseIndex".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    if !CallSiteInfo::IsPromiseAll(frame.op_arrow().op_arrow())
        && !CallSiteInfo::IsPromiseAny(frame.op_arrow().op_arrow())
        && !CallSiteInfo::IsPromiseAllSettled(frame.op_arrow().op_arrow())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(CallSiteInfo::GetSourcePosition(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame))).base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetScriptHash(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetScriptHash(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetScriptHash(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getScriptHash".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getScriptHash".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        CallSiteInfo::GetScriptHash(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)).op_deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetScriptNameOrSourceURL(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetScriptNameOrSourceURL(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetScriptNameOrSourceURL(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getScriptNameOrSourceUrl".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getScriptNameOrSourceUrl".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetScriptNameOrSourceURL(frame.op_arrow().op_arrow())
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetThis(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetThis(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetThis(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_CallSitePrototypeGetThis_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        Builtin_Impl_CallSitePrototypeGetThis_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if CallSiteInfo::IsStrict(frame.op_arrow().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kCallSiteAPIGetThisSloppyCall);
    let this_obj = CallSiteInfo::receiver_or_instance(frame.op_arrow().op_arrow()).base;
    if IsJSReceiver(this_obj) {
        // Get receiver's creation context. Return undefined if not available.
        let receiver_obj = Cast_JSReceiver_Object_Tagged(this_obj, SourceLocation::CurrentIfDebug());
        let mut maybe_creation_context = JSReceiver::GetCreationContext(receiver_obj.op_arrow());
        if !maybe_creation_context.base.base.base.base.base.has_value() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        let creation_context = *optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_creation_context);
        let current_native_context = Isolate::raw_native_context(isolate);
        if current_native_context.base.base.op_ne_1_usize(creation_context.base.base)
            && (ScopeInfo::scope_type(
                Context::scope_info(current_native_context.op_arrow() as *const Context).op_arrow(),
            ) == SHADOW_REALM_SCOPE
                || ScopeInfo::scope_type(Context::scope_info(creation_context.op_arrow() as *const Context).op_arrow())
                    == SHADOW_REALM_SCOPE)
        {
            let isolate___3 = isolate;
            return Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kCallSiteMethodCrossedShadowRealmBoundary,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            Builtin_Impl_CallSitePrototypeGetThis_method_name.p() as *const i8,
                            allocation_type::kYoung,
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    this_obj
}

pub static Builtin_Impl_CallSitePrototypeGetThis_method_name: rt::Const<[i8; 8]> =
    rt::Const::new(rt::chars(b"getThis"));

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetTypeName(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetTypeName(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetTypeName(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getTypeName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"getTypeName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetTypeName(DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)).op_deref()
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsAsync(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsAsync(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsAsync(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isAsync".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isAsync".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsAsync(frame.op_arrow().op_arrow()))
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isConstructor".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isConstructor".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsConstructor(frame.op_arrow().op_arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsEval(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsEval(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsEval(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isEval".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isEval".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsEval(frame.op_arrow().op_arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsNative(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsNative(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsNative(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isNative".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isNative".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsNative(frame.op_arrow().op_arrow()))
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsPromiseAll(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsPromiseAll(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isPromiseAll".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isPromiseAll".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsPromiseAll(frame.op_arrow().op_arrow()))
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsToplevel(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsToplevel(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isToplevel".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"isToplevel".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsToplevel(frame.op_arrow().op_arrow()))
            .base
            .base
            .base,
    )
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        Cast_JSObject_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSObject(receiver),
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::DATA as i32 {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kCallSiteMethod,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = Cast_CallSiteInfo_Object_Handle(
        LookupIterator::GetDataValue(&raw const it, AllowAllocation::new(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                .op_deref()
                .base
                .base,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___3 = isolate;
    if !SerializeCallSiteInfo(isolate, DirectHandle_CallSiteInfo::new_CallSiteInfo(frame), kThrowOnError)
        .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}
