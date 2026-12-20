// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-date-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_descriptors::{
    Builtin_DatePrototypeGetDate_InterfaceDescriptor,
    Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices, Builtin_DatePrototypeGetDay_InterfaceDescriptor,
    Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetFullYear_InterfaceDescriptor,
    Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetHours_InterfaceDescriptor,
    Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor,
    Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetMinutes_InterfaceDescriptor,
    Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetMonth_InterfaceDescriptor,
    Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetSeconds_InterfaceDescriptor,
    Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetTime_InterfaceDescriptor,
    Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor,
    Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor,
    Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeToPrimitive_InterfaceDescriptor,
    Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices,
    Builtin_DatePrototypeValueOf_InterfaceDescriptor,
    Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__utility::pair::{
    make_pair_MachineType_0d3f, make_pair_MachineType_TNode_JSDate_ref, make_pair_MachineType_TNode_Smi_ref,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_03597, __Cr_source_location___impl_value_04dd0,
    __Cr_source_location___impl_value_096187c479ea6e53, __Cr_source_location___impl_value_09769,
    __Cr_source_location___impl_value_0aaf5, __Cr_source_location___impl_value_0bb24,
    __Cr_source_location___impl_value_0c0bb, __Cr_source_location___impl_value_0da00,
    __Cr_source_location___impl_value_10228, __Cr_source_location___impl_value_15715,
    __Cr_source_location___impl_value_1b234, __Cr_source_location___impl_value_1b261,
    __Cr_source_location___impl_value_23e42, __Cr_source_location___impl_value_2b193,
    __Cr_source_location___impl_value_39f02, __Cr_source_location___impl_value_4b88a,
    __Cr_source_location___impl_value_4f909, __Cr_source_location___impl_value_561d9,
    __Cr_source_location___impl_value_59ab3, __Cr_source_location___impl_value_62e6a,
    __Cr_source_location___impl_value_63613, __Cr_source_location___impl_value_6634b,
    __Cr_source_location___impl_value_78dc8, __Cr_source_location___impl_value_79a1c,
    __Cr_source_location___impl_value_7bde8, __Cr_source_location___impl_value_870f6,
    __Cr_source_location___impl_value_89ae8, __Cr_source_location___impl_value_8edd0,
    __Cr_source_location___impl_value_931a5, __Cr_source_location___impl_value_97e95,
    __Cr_source_location___impl_value_a4d51, __Cr_source_location___impl_value_a7ce4,
    __Cr_source_location___impl_value_ac1c7, __Cr_source_location___impl_value_adc29,
    __Cr_source_location___impl_value_aeab0, __Cr_source_location___impl_value_b082d,
    __Cr_source_location___impl_value_c3c82, __Cr_source_location___impl_value_c9e20,
    __Cr_source_location___impl_value_ce413, __Cr_source_location___impl_value_cf9c5,
    __Cr_source_location___impl_value_d40b6, __Cr_source_location___impl_value_d518d,
    __Cr_source_location___impl_value_d77c9, __Cr_source_location___impl_value_d781e,
    __Cr_source_location___impl_value_f637b,
};
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_1;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_HeapObject, TNode_Int32T, TNode_IntegralT, TNode_MaybeObject, TNode_Object,
    TNode_String_,
};
use crate::src::common::globals::{branch_hint, goto_hint, kTaggedSize, ordinary_to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode_Object_0,
};
use crate::src::copies::lib::__optional::optional::{optional_MachineType, optional_TNode_Object};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::objects::instance_type::JS_DATE_TYPE;
use crate::src::objects::js_objects::JSDate;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl DateBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn Generate_IsDateCheck(this: *mut Self, context: TNode_Context, receiver: TNode_Object) {
        let mut ok = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut ok,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _ok = rt::guard(&raw mut ok);
        let mut receiver_not_date = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut receiver_not_date,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _receiver_not_date = rt::guard(&raw mut receiver_not_date);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(receiver),
            )),
            &raw mut receiver_not_date,
            goto_hint::kNone,
        );
        let receiver_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(receiver_instance_type),
                JS_DATE_TYPE as i32,
            )),
            &raw mut ok,
            &raw mut receiver_not_date,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut receiver_not_date);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kNotDateObject,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ok);
    }

    pub unsafe fn Generate_DatePrototype_GetField(
        this: *mut Self,
        context: TNode_Context,
        receiver: TNode_Object,
        field_index: i32,
    ) {
        Self::Generate_IsDateCheck(this, context, receiver);
        let date_receiver = CodeAssembler_CheckedNode_Object_1::to_TNode_JSDate_JSDate(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, receiver, rt::EMPTY.as_ptr()),
        );
        // Load the specified date field, falling back to the runtime as necessary.
        if field_index < JSDate::kFirstUncachedField as i32 {
            let mut stamp_mismatch = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut stamp_mismatch,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _stamp_mismatch = rt::guard(&raw mut stamp_mismatch);
            let date_cache_stamp = CodeAssembler::Load_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IsolateField(
                    &raw mut (*this).base.base_CodeAssembler,
                    isolate_field_id::kDateCacheStamp,
                )
                .to_Node_ptr(),
            );
            let cache_stamp = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSDate(date_receiver),
                offset_of!(JSDate, cache_stamp_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(date_cache_stamp),
                    TNode_0ae0::new_Object(cache_stamp),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7ce4.p() }),
                )),
                &raw mut stamp_mismatch,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSDate(date_receiver),
                    (offset_of!(JSDate, year_) as i32).wrapping_add(field_index.wrapping_mul(kTaggedSize)),
                ),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut stamp_mismatch);
        }
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address_Isolate_ptr(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        let field_index_smi = CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, field_index);
        let function = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::get_date_field_function(),
        );
        let result = CodeAssembler_CheckedNode_Object_0::to_TNode_Object_Object(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_740b(
                &raw mut (*this).base.base_CodeAssembler,
                function.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
                make_pair_MachineType_TNode_JSDate_ref(MachineType::AnyTagged(), date_receiver),
                make_pair_MachineType_TNode_Smi_ref(MachineType::AnyTagged(), field_index_smi),
            ),
            rt::EMPTY.as_ptr(),
        ));
        if field_index == JSDate::kTimezoneOffset as i32 {
            // The offset comes back in milliseconds because the C function runs under
            // DisallowGarbageCollection and cannot allocate the HeapNumber that a
            // fractional-minute offset needs. Divide here instead. The cached path
            // above would skip this, so the field must be uncached.
            let mut if_nan = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_nan,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_nan = rt::guard(&raw mut if_nan);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(result),
                )),
                &raw mut if_nan,
                goto_hint::kNone,
            );
            let offset_ms = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            ));
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_Number(CodeStubAssembler::ChangeFloat64ToTagged(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Float64Div(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::SmiToFloat64(this as *mut CodeStubAssembler, offset_ms),
                        CodeAssembler::Float64Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            DateCache::kMsPerMin as f64,
                        ),
                    ),
                )),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_nan);
        }
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Generate {
    pub unsafe fn DatePrototypeGetDate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetDateAssembler);
        DatePrototypeGetDateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetDate".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            94,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetDate);
        DatePrototypeGetDateAssembler::GenerateDatePrototypeGetDateImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetDateAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetDateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetDateAssembler) { DatePrototypeGetDateAssembler::dtor(this) }
}

impl DatePrototypeGetDateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetDateImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetDate_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d518d.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetDate_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10228.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kDay as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetDay(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetDayAssembler);
        DatePrototypeGetDayAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetDay".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            101,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetDay);
        DatePrototypeGetDayAssembler::GenerateDatePrototypeGetDayImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetDayAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetDayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetDayAssembler) { DatePrototypeGetDayAssembler::dtor(this) }
}

impl DatePrototypeGetDayAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetDayImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetDay_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62e6a.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetDay_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23e42.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kWeekday as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetFullYear(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetFullYearAssembler);
        DatePrototypeGetFullYearAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetFullYear".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            108,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetFullYear);
        DatePrototypeGetFullYearAssembler::GenerateDatePrototypeGetFullYearImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetFullYearAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetFullYearAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetFullYearAssembler) { DatePrototypeGetFullYearAssembler::dtor(this) }
}

impl DatePrototypeGetFullYearAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetFullYearImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetFullYear_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f637b.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetFullYear_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39f02.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kYear as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetHours(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetHoursAssembler);
        DatePrototypeGetHoursAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetHours".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            115,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetHours);
        DatePrototypeGetHoursAssembler::GenerateDatePrototypeGetHoursImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetHoursAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetHoursAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetHoursAssembler) { DatePrototypeGetHoursAssembler::dtor(this) }
}

impl DatePrototypeGetHoursAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetHoursImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetHours_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b234.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetHours_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4d51.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kHour as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetMilliseconds(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetMillisecondsAssembler);
        DatePrototypeGetMillisecondsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetMilliseconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            122,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetMilliseconds);
        DatePrototypeGetMillisecondsAssembler::GenerateDatePrototypeGetMillisecondsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMillisecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetMillisecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMillisecondsAssembler) {
        DatePrototypeGetMillisecondsAssembler::dtor(this)
    }
}

impl DatePrototypeGetMillisecondsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetMillisecondsImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ac1c7.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d781e.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kMillisecond as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetMinutes(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetMinutesAssembler);
        DatePrototypeGetMinutesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetMinutes".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetMinutes);
        DatePrototypeGetMinutesAssembler::GenerateDatePrototypeGetMinutesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMinutesAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetMinutesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMinutesAssembler) { DatePrototypeGetMinutesAssembler::dtor(this) }
}

impl DatePrototypeGetMinutesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetMinutesImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetMinutes_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_adc29.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetMinutes_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c3c82.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kMinute as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetMonth(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetMonthAssembler);
        DatePrototypeGetMonthAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetMonth".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetMonth);
        DatePrototypeGetMonthAssembler::GenerateDatePrototypeGetMonthImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMonthAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetMonthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMonthAssembler) { DatePrototypeGetMonthAssembler::dtor(this) }
}

impl DatePrototypeGetMonthAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetMonthImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetMonth_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_931a5.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetMonth_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_79a1c.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kMonth as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetSeconds(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetSecondsAssembler);
        DatePrototypeGetSecondsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetSeconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            143,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetSeconds);
        DatePrototypeGetSecondsAssembler::GenerateDatePrototypeGetSecondsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetSecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetSecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetSecondsAssembler) { DatePrototypeGetSecondsAssembler::dtor(this) }
}

impl DatePrototypeGetSecondsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetSecondsImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetSeconds_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0da00.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetSeconds_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0c0bb.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kSecond as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetTime(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetTimeAssembler);
        DatePrototypeGetTimeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetTime".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            150,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetTime);
        DatePrototypeGetTimeAssembler::GenerateDatePrototypeGetTimeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetTimeAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetTimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetTimeAssembler) { DatePrototypeGetTimeAssembler::dtor(this) }
}

impl DatePrototypeGetTimeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetTimeImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetTime_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2b193.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetTime_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0bb24.p() }),
        );
        DateBuiltinsAssembler::Generate_IsDateCheck(this as *mut DateBuiltinsAssembler, context, receiver);
        let date_receiver =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSDate_JSDate(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeFloat64ToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadObjectField_Float64T(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_JSDate(date_receiver),
                    offset_of!(JSDate, value_) as i32,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetTimezoneOffset(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetTimezoneOffsetAssembler);
        DatePrototypeGetTimezoneOffsetAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetTimezoneOffset".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            160,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetTimezoneOffset);
        DatePrototypeGetTimezoneOffsetAssembler::GenerateDatePrototypeGetTimezoneOffsetImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetTimezoneOffsetAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetTimezoneOffsetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetTimezoneOffsetAssembler) {
        DatePrototypeGetTimezoneOffsetAssembler::dtor(this)
    }
}

impl DatePrototypeGetTimezoneOffsetAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetTimezoneOffsetImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f909.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8edd0.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kTimezoneOffset as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCDate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCDateAssembler);
        DatePrototypeGetUTCDateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCDate".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            167,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCDate);
        DatePrototypeGetUTCDateAssembler::GenerateDatePrototypeGetUTCDateImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCDateAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCDateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCDateAssembler) { DatePrototypeGetUTCDateAssembler::dtor(this) }
}

impl DatePrototypeGetUTCDateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCDateImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c9e20.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_096187c479ea6e53.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kDayUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCDay(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCDayAssembler);
        DatePrototypeGetUTCDayAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCDay".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            174,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCDay);
        DatePrototypeGetUTCDayAssembler::GenerateDatePrototypeGetUTCDayImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCDayAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCDayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCDayAssembler) { DatePrototypeGetUTCDayAssembler::dtor(this) }
}

impl DatePrototypeGetUTCDayAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCDayImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d40b6.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b082d.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kWeekdayUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCFullYear(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCFullYearAssembler);
        DatePrototypeGetUTCFullYearAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCFullYear".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            181,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCFullYear);
        DatePrototypeGetUTCFullYearAssembler::GenerateDatePrototypeGetUTCFullYearImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCFullYearAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCFullYearAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCFullYearAssembler) {
        DatePrototypeGetUTCFullYearAssembler::dtor(this)
    }
}

impl DatePrototypeGetUTCFullYearAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCFullYearImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6634b.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d77c9.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kYearUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCHours(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCHoursAssembler);
        DatePrototypeGetUTCHoursAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCHours".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            188,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCHours);
        DatePrototypeGetUTCHoursAssembler::GenerateDatePrototypeGetUTCHoursImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCHoursAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCHoursAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCHoursAssembler) { DatePrototypeGetUTCHoursAssembler::dtor(this) }
}

impl DatePrototypeGetUTCHoursAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCHoursImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aeab0.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_870f6.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kHourUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCMilliseconds(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCMillisecondsAssembler);
        DatePrototypeGetUTCMillisecondsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCMilliseconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            195,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCMilliseconds);
        DatePrototypeGetUTCMillisecondsAssembler::GenerateDatePrototypeGetUTCMillisecondsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMillisecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCMillisecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMillisecondsAssembler) {
        DatePrototypeGetUTCMillisecondsAssembler::dtor(this)
    }
}

impl DatePrototypeGetUTCMillisecondsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCMillisecondsImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b261.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78dc8.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kMillisecondUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCMinutes(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCMinutesAssembler);
        DatePrototypeGetUTCMinutesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCMinutes".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            202,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCMinutes);
        DatePrototypeGetUTCMinutesAssembler::GenerateDatePrototypeGetUTCMinutesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMinutesAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCMinutesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMinutesAssembler) {
        DatePrototypeGetUTCMinutesAssembler::dtor(this)
    }
}

impl DatePrototypeGetUTCMinutesAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCMinutesImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04dd0.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09769.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kMinuteUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCMonth(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCMonthAssembler);
        DatePrototypeGetUTCMonthAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCMonth".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            209,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCMonth);
        DatePrototypeGetUTCMonthAssembler::GenerateDatePrototypeGetUTCMonthImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMonthAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCMonthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMonthAssembler) { DatePrototypeGetUTCMonthAssembler::dtor(this) }
}

impl DatePrototypeGetUTCMonthAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCMonthImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_15715.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03597.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kMonthUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeGetUTCSeconds(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeGetUTCSecondsAssembler);
        DatePrototypeGetUTCSecondsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeGetUTCSeconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            216,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeGetUTCSeconds);
        DatePrototypeGetUTCSecondsAssembler::GenerateDatePrototypeGetUTCSecondsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCSecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeGetUTCSecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCSecondsAssembler) {
        DatePrototypeGetUTCSecondsAssembler::dtor(this)
    }
}

impl DatePrototypeGetUTCSecondsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeGetUTCSecondsImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4b88a.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7bde8.p() }),
        );
        DateBuiltinsAssembler::Generate_DatePrototype_GetField(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDate::kSecondUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeValueOf(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeValueOfAssembler);
        DatePrototypeValueOfAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeValueOf".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            223,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::DatePrototypeValueOf);
        DatePrototypeValueOfAssembler::GenerateDatePrototypeValueOfImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeValueOfAssembler {
    pub base: DateBuiltinsAssembler,
}

impl rt::Destroy for DatePrototypeValueOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeValueOfAssembler) { DatePrototypeValueOfAssembler::dtor(this) }
}

impl DatePrototypeValueOfAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::ctor(this as *mut DateBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeValueOfImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeValueOf_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89ae8.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeValueOf_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf9c5.p() }),
        );
        DateBuiltinsAssembler::Generate_IsDateCheck(this as *mut DateBuiltinsAssembler, context, receiver);
        let date_receiver =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSDate_JSDate(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeFloat64ToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadObjectField_Float64T(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_JSDate(date_receiver),
                    offset_of!(JSDate, value_) as i32,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateBuiltinsAssembler::dtor(this as *mut DateBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn DatePrototypeToPrimitive(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DatePrototypeToPrimitiveAssembler);
        DatePrototypeToPrimitiveAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DatePrototypeToPrimitive".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            233,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::DatePrototypeToPrimitive);
        DatePrototypeToPrimitiveAssembler::GenerateDatePrototypeToPrimitiveImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeToPrimitiveAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for DatePrototypeToPrimitiveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeToPrimitiveAssembler) { DatePrototypeToPrimitiveAssembler::dtor(this) }
}

impl DatePrototypeToPrimitiveAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDatePrototypeToPrimitiveImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_DatePrototypeToPrimitive_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0aaf5.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeToPrimitive_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_59ab3.p() }),
        );
        let hint = Self::Parameter_Object(
            this,
            Builtin_DatePrototypeToPrimitive_InterfaceDescriptor::kHint,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_561d9.p() }),
        );
        // Check if the {receiver} is actually a JSReceiver.
        let mut receiver_is_invalid = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut receiver_is_invalid,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _receiver_is_invalid = rt::guard(&raw mut receiver_is_invalid);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(receiver),
            )),
            &raw mut receiver_is_invalid,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitive(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut receiver_is_invalid,
            goto_hint::kNone,
        );
        // Dispatch to the appropriate OrdinaryToPrimitive builtin.
        let mut hint_is_number = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut hint_is_number,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _hint_is_number = rt::guard(&raw mut hint_is_number);
        let mut hint_is_string = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut hint_is_string,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _hint_is_string = rt::guard(&raw mut hint_is_string);
        let mut hint_is_invalid = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut hint_is_invalid,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _hint_is_invalid = rt::guard(&raw mut hint_is_invalid);
        // Fast cases for internalized strings.
        let number_string = TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::NumberStringConstant(
            this as *mut CodeStubAssembler,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(hint),
                TNode_0ae0::new_String_(number_string),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_63613.p() }),
            )),
            &raw mut hint_is_number,
            goto_hint::kNone,
        );
        let default_string = TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::DefaultStringConstant(
            this as *mut CodeStubAssembler,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(hint),
                TNode_0ae0::new_String_(default_string),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97e95.p() }),
            )),
            &raw mut hint_is_string,
            goto_hint::kNone,
        );
        let string_string = TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::StringStringConstant(
            this as *mut CodeStubAssembler,
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(hint),
                TNode_0ae0::new_String_(string_string),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ce413.p() }),
            )),
            &raw mut hint_is_string,
            goto_hint::kNone,
        );
        // Slow-case with actual string comparisons.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(hint),
            )),
            &raw mut hint_is_invalid,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    hint,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut hint_is_invalid,
            goto_hint::kNone,
        );
        let hint_length = CodeStubAssembler::LoadStringLengthAsWord(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::GotoIfStringEqual(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
            hint_length,
            number_string,
            &raw mut hint_is_number,
        );
        CodeStubAssembler::GotoIfStringEqual(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
            hint_length,
            default_string,
            &raw mut hint_is_string,
        );
        CodeStubAssembler::GotoIfStringEqual(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
            hint_length,
            string_string,
            &raw mut hint_is_string,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut hint_is_invalid);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut hint_is_number);
        let builtin = Builtins::OrdinaryToPrimitive(ordinary_to_primitive_hint::kNumber);
        let result = CodeAssembler::CallBuiltin_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            receiver,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut hint_is_string);
        let builtin = Builtins::OrdinaryToPrimitive(ordinary_to_primitive_hint::kString);
        let result = CodeAssembler::CallBuiltin_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            receiver,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut hint_is_invalid);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kInvalidHint,
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(hint),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut receiver_is_invalid);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kIncompatibleMethodReceiver,
            optional_TNode_Object::new_TNode_String__0(CodeAssembler::StringConstant(
                &raw mut (*this).base.base_CodeAssembler,
                c"Date.prototype [ @@toPrimitive ]".as_ptr(),
            )),
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(receiver),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}
