// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-callsite.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::opaque::AllowAllocationTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{SHADOW_REALM_SCOPE, allocation_type, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::call_site_info::{CallSiteInfo, SerializeCallSiteInfo};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{IsJSFunction, IsJSObject, IsJSReceiver};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn IsSecurityTokenCompatible(isolate: *mut Isolate, frame: DirectHandle<CallSiteInfo>) -> bool {
    let mut current_native_context = Isolate::raw_native_context(isolate);
    let is_compatible = IsSecurityTokenCompatible_Lambda { current_native_context: &raw mut current_native_context };
    IsSecurityTokenCompatible_Lambda::call(
        &raw const is_compatible,
        CallSiteInfo::function(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
    ) && IsSecurityTokenCompatible_Lambda::call(
        &raw const is_compatible,
        CallSiteInfo::receiver_or_instance(frame.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSecurityTokenCompatible_Lambda {
    pub current_native_context: *mut internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
}

impl IsSecurityTokenCompatible_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Tagged_Object) -> bool {
        if !IsJSReceiver(obj) {
            return true;
        }
        let mut maybe_creation_context = JSReceiver::GetCreationContext(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        if maybe_creation_context.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let cc = *optional_Tagged_NativeContext::__Cr_value_f7c19(&raw mut maybe_creation_context);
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
        return FactoryBase::<Factory>::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )
        .internal_op_deref_const_fd519()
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(
        CallSiteInfo::GetColumnNumber(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)),
        isolate,
    )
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingColumnNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(
        CallSiteInfo::GetEnclosingColumnNumber(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)),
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEnclosingLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(
        CallSiteInfo::GetEnclosingLineNumber(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)),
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEvalOrigin".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getEvalOrigin".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    let mut result = DirectHandle::<PrimitiveHeapObject>::new();
    let isolate_4 = isolate;
    if !CallSiteInfo::GetEvalOrigin(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFileName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFileName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetScriptName(frame.internal_op_arrow_const_e867b().op_arrow())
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_CallSitePrototypeGetFunction_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_CallSitePrototypeGetFunction_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let func_obj = CallSiteInfo::function(frame.internal_op_arrow_const_e867b().op_arrow()).base;
    if CallSiteInfo::IsStrict(frame.internal_op_arrow_const_e867b().op_arrow())
        || (IsJSFunction(func_obj)
            && SharedFunctionInfo::is_toplevel(
                JSFunction::shared(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        func_obj,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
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
        let function_obj = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
            func_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut maybe_creation_context = JSReceiver::GetCreationContext(function_obj.op_arrow());
        if !maybe_creation_context.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        let creation_context = *optional_Tagged_NativeContext::__Cr_value_f7c19(&raw mut maybe_creation_context);
        let current_native_context = Isolate::raw_native_context(isolate);
        // ShadowRealms have a boundary: references to outside objects must not
        // exist in the ShadowRealm, and references to ShadowRealm objects must
        // not exist outside the ShadowRealm.
        if current_native_context.base.base.op_ne::<1>(creation_context.base.base)
            && (ScopeInfo::scope_type(
                Context::scope_info(current_native_context.op_arrow() as *const Context).op_arrow(),
            ) == SHADOW_REALM_SCOPE
                || ScopeInfo::scope_type(Context::scope_info(creation_context.op_arrow() as *const Context).op_arrow())
                    == SHADOW_REALM_SCOPE)
        {
            let isolate_4 = isolate;
            return Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kCallSiteMethodCrossedShadowRealmBoundary,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            Builtin_Impl_CallSitePrototypeGetFunction_method_name.p() as *const i8,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
    }
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kCallSiteAPIGetFunctionSloppyCall);
    CallSiteInfo::function(frame.internal_op_arrow_const_e867b().op_arrow()).base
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFunctionName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getFunctionName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    let func_obj = CallSiteInfo::function(frame.internal_op_arrow_const_e867b().op_arrow()).base;
    if IsJSReceiver(func_obj) {
        // Get function's creation context. Return null if not available.
        let function_obj = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
            func_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let maybe_creation_context = JSReceiver::GetCreationContext(function_obj.op_arrow());
        if !maybe_creation_context.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        CallSiteInfo::GetFunctionName(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame))
            .internal_op_deref_const_6bcd5()
            .base
            .base,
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getLineNumber".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    PositiveNumberOrNull(
        CallSiteInfo::GetLineNumber(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)),
        isolate,
    )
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getMethodName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getMethodName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetMethodName(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame))
        .internal_op_deref_const_1a7e3()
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPosition".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPosition".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(CallSiteInfo::GetSourcePosition(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)))
            .base,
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPromiseIndex".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getPromiseIndex".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    if !CallSiteInfo::IsPromiseAll(frame.internal_op_arrow_const_e867b().op_arrow())
        && !CallSiteInfo::IsPromiseAny(frame.internal_op_arrow_const_e867b().op_arrow())
        && !CallSiteInfo::IsPromiseAllSettled(frame.internal_op_arrow_const_e867b().op_arrow())
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(CallSiteInfo::GetSourcePosition(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)))
            .base,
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptHash".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptHash".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        CallSiteInfo::GetScriptHash(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame))
            .internal_op_deref_const_6bcd5()
            .base
            .base,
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptNameOrSourceUrl".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getScriptNameOrSourceUrl".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetScriptNameOrSourceURL(frame.internal_op_arrow_const_e867b().op_arrow())
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeGetThis(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeGetThis(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeGetThis(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_CallSitePrototypeGetThis_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        Builtin_Impl_CallSitePrototypeGetThis_method_name.p() as *const i8,
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if CallSiteInfo::IsStrict(frame.internal_op_arrow_const_e867b().op_arrow()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kCallSiteAPIGetThisSloppyCall);
    let this_obj = CallSiteInfo::receiver_or_instance(frame.internal_op_arrow_const_e867b().op_arrow()).base;
    if IsJSReceiver(this_obj) {
        // Get receiver's creation context. Return undefined if not available.
        let receiver_obj = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
            this_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut maybe_creation_context = JSReceiver::GetCreationContext(receiver_obj.op_arrow());
        if !maybe_creation_context.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        let creation_context = *optional_Tagged_NativeContext::__Cr_value_f7c19(&raw mut maybe_creation_context);
        let current_native_context = Isolate::raw_native_context(isolate);
        // ShadowRealms have a boundary: references to outside objects must not
        // exist in the ShadowRealm, and references to ShadowRealm objects must
        // not exist outside the ShadowRealm.
        if current_native_context.base.base.op_ne::<1>(creation_context.base.base)
            && (ScopeInfo::scope_type(
                Context::scope_info(current_native_context.op_arrow() as *const Context).op_arrow(),
            ) == SHADOW_REALM_SCOPE
                || ScopeInfo::scope_type(Context::scope_info(creation_context.op_arrow() as *const Context).op_arrow())
                    == SHADOW_REALM_SCOPE)
        {
            let isolate_4 = isolate;
            return Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kCallSiteMethodCrossedShadowRealmBoundary,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            Builtin_Impl_CallSitePrototypeGetThis_method_name.p() as *const i8,
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getTypeName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"getTypeName".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    CallSiteInfo::GetTypeName(DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame))
        .internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn CallSitePrototypeIsAsync(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_CallSitePrototypeIsAsync(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_CallSitePrototypeIsAsync(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isAsync".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isAsync".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsAsync(frame.internal_op_arrow_const_e867b().op_arrow()))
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isConstructor".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isConstructor".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsConstructor(frame.internal_op_arrow_const_e867b().op_arrow()))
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isEval".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isEval".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsEval(frame.internal_op_arrow_const_e867b().op_arrow()))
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isNative".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isNative".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsNative(frame.internal_op_arrow_const_e867b().op_arrow()))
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isPromiseAll".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isPromiseAll".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsPromiseAll(frame.internal_op_arrow_const_e867b().op_arrow()))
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isToplevel".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"isToplevel".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(CallSiteInfo::IsToplevel(frame.internal_op_arrow_const_e867b().op_arrow()))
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
    if !IsJSObject(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSObject>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(receiver),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        LookupIterator::OWN_SKIP_INTERCEPTOR,
    );
    if LookupIterator::state(it) != LookupIterator::DATA {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kCallSiteMethod,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let frame = internal_Cast_T_SourceLocation_520_d4b93::<Object, CallSiteInfo>(
        LookupIterator::GetDataValue(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        SourceLocation::CurrentIfDebug(),
    );
    if !IsSecurityTokenCompatible(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame)) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_4 = isolate;
    if !SerializeCallSiteInfo(isolate, DirectHandle::<CallSiteInfo>::internal_new_T_674_f08ef(frame), kThrowOnError)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}
