// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-date-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1054_VALUE, SOURCE_LOCATION_IMPL_1077_VALUE, SOURCE_LOCATION_IMPL_1133_VALUE,
    SOURCE_LOCATION_IMPL_1142_VALUE, SOURCE_LOCATION_IMPL_1148_VALUE, SOURCE_LOCATION_IMPL_1164_VALUE,
    SOURCE_LOCATION_IMPL_1166_VALUE, SOURCE_LOCATION_IMPL_1170_VALUE, SOURCE_LOCATION_IMPL_1297_VALUE,
    SOURCE_LOCATION_IMPL_129_VALUE, SOURCE_LOCATION_IMPL_1363_VALUE, SOURCE_LOCATION_IMPL_1395_VALUE,
    SOURCE_LOCATION_IMPL_1453_VALUE, SOURCE_LOCATION_IMPL_1473_VALUE, SOURCE_LOCATION_IMPL_1579_VALUE,
    SOURCE_LOCATION_IMPL_1596_VALUE, SOURCE_LOCATION_IMPL_1601_VALUE, SOURCE_LOCATION_IMPL_1628_VALUE,
    SOURCE_LOCATION_IMPL_1645_VALUE, SOURCE_LOCATION_IMPL_1695_VALUE, SOURCE_LOCATION_IMPL_16_VALUE,
    SOURCE_LOCATION_IMPL_1872_VALUE, SOURCE_LOCATION_IMPL_1877_VALUE, SOURCE_LOCATION_IMPL_1892_VALUE,
    SOURCE_LOCATION_IMPL_1905_VALUE, SOURCE_LOCATION_IMPL_1951_VALUE, SOURCE_LOCATION_IMPL_1962_VALUE,
    SOURCE_LOCATION_IMPL_1981_VALUE, SOURCE_LOCATION_IMPL_2000_VALUE, SOURCE_LOCATION_IMPL_2001_VALUE,
    SOURCE_LOCATION_IMPL_200_VALUE, SOURCE_LOCATION_IMPL_245_VALUE, SOURCE_LOCATION_IMPL_317_VALUE,
    SOURCE_LOCATION_IMPL_375_VALUE, SOURCE_LOCATION_IMPL_420_VALUE, SOURCE_LOCATION_IMPL_479_VALUE,
    SOURCE_LOCATION_IMPL_606_VALUE, SOURCE_LOCATION_IMPL_642_VALUE, SOURCE_LOCATION_IMPL_652_VALUE,
    SOURCE_LOCATION_IMPL_733_VALUE, SOURCE_LOCATION_IMPL_742_VALUE, SOURCE_LOCATION_IMPL_775_VALUE,
    SOURCE_LOCATION_IMPL_791_VALUE, SOURCE_LOCATION_IMPL_862_VALUE, SOURCE_LOCATION_IMPL_947_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::define_code_stub_assembler_macros::bind;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, IntegralT, TNode};
use crate::src::common::globals::{BranchHint, GotoHint, OrdinaryToPrimitiveHint, TAGGED_SIZE};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, cast_2,
};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::{JSDate, JSDateFieldIndex};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{MaybeObject, UnionHeapObject};
use rt::offset_of;

// -----------------------------------------------------------------------------
// ES6 section 20.3 Date Objects

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl DateBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn generate_is_date_check(this: *mut Self, context: TNode<Context>, receiver: TNode<Object>) {
        rt::object!(
            ok = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            receiver_not_date = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(receiver),
            )),
            receiver_not_date,
            GotoHint::None,
        );
        let receiver_instance_type =
            CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast_2!(this, receiver));
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_DATE_TYPE as i32,
            )),
            ok,
            receiver_not_date,
            BranchHint::None,
        );
        // Raise a type_error if the receiver is not a date.
        bind!(this, receiver_not_date);
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::NotDateObject,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        bind!(this, ok);
    }

    pub unsafe fn generate_date_prototype_get_field(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<Object>,
        field_index: i32,
    ) {
        Self::generate_is_date_check(this, context, receiver);
        let date_receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_date_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        // Load the specified date field, falling back to the runtime as necessary.
        if field_index < JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32 {
            rt::object!(
                stamp_mismatch = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let date_cache_stamp = CodeAssembler::load_object(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::isolate_field(&raw mut (*this).base.base_code_assembler, IsolateFieldId::DateCacheStamp)
                    .to_node_ptr(),
            );
            let cache_stamp = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                offset_of!(JSDate, cache_stamp) as i32,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(date_cache_stamp),
                    TNode::<UnionHeapObject>::from_t_node_object(cache_stamp),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_16_VALUE.p() }),
                )),
                stamp_mismatch,
                GotoHint::None,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                    (offset_of!(JSDate, year) as i32).wrapping_add(field_index.wrapping_mul(TAGGED_SIZE)),
                ),
            );
            bind!(this, stamp_mismatch);
        }
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address_with_isolate(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )),
        );
        let field_index_smi = CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, field_index);
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::get_date_field_function(),
        );
        let result = <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function::<ExternalReference, JSDate, Smi>(
                &raw mut (*this).base.base_code_assembler,
                function.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::AnyTagged()),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
                make_pair::<MachineType, TNode<JSDate>>(MachineType::AnyTagged(), date_receiver),
                make_pair::<MachineType, TNode<Smi>>(MachineType::AnyTagged(), field_index_smi),
            ),
            rt::EMPTY.as_ptr(),
        ));
        if field_index == JSDateFieldIndex::TimezoneOffset as i32 {
            // The offset comes back in milliseconds because the C function runs under
            // DisallowGarbageCollection and cannot allocate the HeapNumber that a
            // fractional-minute offset needs. Divide here instead. The cached path
            // above would skip this, so the field must be uncached.
            const { assert!(JSDateFieldIndex::TimezoneOffset as i32 >= JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32) };
            rt::object!(
                if_nan = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(result),
                )),
                if_nan,
                GotoHint::None,
            );
            let offset_ms =
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    result,
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::return_(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::float64_div(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::smi_to_float64(this as *mut CodeStubAssembler, offset_ms),
                        CodeAssembler::float64_constant(
                            &raw mut (*this).base.base_code_assembler,
                            DateCache::MS_PER_MIN as f64,
                        ),
                    ),
                )),
            );
            bind!(this, if_nan);
        }
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getdate
    pub unsafe fn DatePrototypeGetDate(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getdate
        rt::object!(assembler = DatePrototypeGetDateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetDate".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            94,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetDate);
        DatePrototypeGetDateAssembler::generate_date_prototype_get_date_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetDateAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetDateAssembler {
    pub unsafe fn generate_date_prototype_get_date_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1453_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1473_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Day as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getdate
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getdate
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetDateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetDateAssembler) { DatePrototypeGetDateAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getday
    pub unsafe fn DatePrototypeGetDay(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getday
        rt::object!(assembler = DatePrototypeGetDayAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetDay".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            101,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetDay);
        DatePrototypeGetDayAssembler::generate_date_prototype_get_day_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetDayAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetDayAssembler {
    pub unsafe fn generate_date_prototype_get_day_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2001_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1579_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Weekday as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getday
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getday
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetDayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetDayAssembler) { DatePrototypeGetDayAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    pub unsafe fn DatePrototypeGetFullYear(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getfullyear
        rt::object!(assembler = DatePrototypeGetFullYearAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetFullYear".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            108,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetFullYear);
        DatePrototypeGetFullYearAssembler::generate_date_prototype_get_full_year_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetFullYearAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetFullYearAssembler {
    pub unsafe fn generate_date_prototype_get_full_year_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1170_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_742_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Year as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getfullyear
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetFullYearAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetFullYearAssembler) { DatePrototypeGetFullYearAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.gethours
    pub unsafe fn DatePrototypeGetHours(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.gethours
        rt::object!(assembler = DatePrototypeGetHoursAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetHours".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            115,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetHours);
        DatePrototypeGetHoursAssembler::generate_date_prototype_get_hours_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetHoursAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetHoursAssembler {
    pub unsafe fn generate_date_prototype_get_hours_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1628_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_733_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Hour as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.gethours
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.gethours
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetHoursAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetHoursAssembler) { DatePrototypeGetHoursAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
    pub unsafe fn DatePrototypeGetMilliseconds(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
        rt::object!(assembler = DatePrototypeGetMillisecondsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetMilliseconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            122,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetMilliseconds);
        DatePrototypeGetMillisecondsAssembler::generate_date_prototype_get_milliseconds_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMillisecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetMillisecondsAssembler {
    pub unsafe fn generate_date_prototype_get_milliseconds_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1905_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1892_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Millisecond as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetMillisecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMillisecondsAssembler) {
        DatePrototypeGetMillisecondsAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getminutes
    pub unsafe fn DatePrototypeGetMinutes(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getminutes
        rt::object!(assembler = DatePrototypeGetMinutesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetMinutes".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetMinutes);
        DatePrototypeGetMinutesAssembler::generate_date_prototype_get_minutes_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMinutesAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetMinutesAssembler {
    pub unsafe fn generate_date_prototype_get_minutes_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_375_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1164_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Minute as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getminutes
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getminutes
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetMinutesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMinutesAssembler) { DatePrototypeGetMinutesAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getmonth
    pub unsafe fn DatePrototypeGetMonth(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getmonth
        rt::object!(assembler = DatePrototypeGetMonthAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetMonth".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetMonth);
        DatePrototypeGetMonthAssembler::generate_date_prototype_get_month_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMonthAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetMonthAssembler {
    pub unsafe fn generate_date_prototype_get_month_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_245_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_129_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Month as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getmonth
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getmonth
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetMonthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMonthAssembler) { DatePrototypeGetMonthAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getseconds
    pub unsafe fn DatePrototypeGetSeconds(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getseconds
        rt::object!(assembler = DatePrototypeGetSecondsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetSeconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            143,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetSeconds);
        DatePrototypeGetSecondsAssembler::generate_date_prototype_get_seconds_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetSecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetSecondsAssembler {
    pub unsafe fn generate_date_prototype_get_seconds_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_642_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_862_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::Second as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getseconds
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetSecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetSecondsAssembler) { DatePrototypeGetSecondsAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.gettime
    pub unsafe fn DatePrototypeGetTime(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.gettime
        rt::object!(assembler = DatePrototypeGetTimeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetTime".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            150,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetTime);
        DatePrototypeGetTimeAssembler::generate_date_prototype_get_time_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetTimeAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetTimeAssembler {
    pub unsafe fn generate_date_prototype_get_time_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1601_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_775_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_is_date_check(this as *mut DateBuiltinsAssembler, context, receiver);
        let date_receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_date_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_as_float64_t(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                    offset_of!(JSDate, value) as i32,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.gettime
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.gettime
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetTimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetTimeAssembler) { DatePrototypeGetTimeAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
    pub unsafe fn DatePrototypeGetTimezoneOffset(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
        rt::object!(assembler = DatePrototypeGetTimezoneOffsetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetTimezoneOffset".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            160,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::DatePrototypeGetTimezoneOffset,
        );
        DatePrototypeGetTimezoneOffsetAssembler::generate_date_prototype_get_timezone_offset_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetTimezoneOffsetAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetTimezoneOffsetAssembler {
    pub unsafe fn generate_date_prototype_get_timezone_offset_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_652_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::TimezoneOffset as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetTimezoneOffsetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetTimezoneOffsetAssembler) {
        DatePrototypeGetTimezoneOffsetAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcdate
    pub unsafe fn DatePrototypeGetUTCDate(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcdate
        rt::object!(assembler = DatePrototypeGetUTCDateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCDate".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            167,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCDate);
        DatePrototypeGetUTCDateAssembler::generate_date_prototype_get_utc_date_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCDateAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCDateAssembler {
    pub unsafe fn generate_date_prototype_get_utc_date_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1395_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1951_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::DayUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcdate
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcdate
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCDateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCDateAssembler) { DatePrototypeGetUTCDateAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcday
    pub unsafe fn DatePrototypeGetUTCDay(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcday
        rt::object!(assembler = DatePrototypeGetUTCDayAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCDay".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            174,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCDay);
        DatePrototypeGetUTCDayAssembler::generate_date_prototype_get_utc_day_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCDayAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCDayAssembler {
    pub unsafe fn generate_date_prototype_get_utc_day_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_200_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1297_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::WeekdayUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcday
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcday
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCDayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCDayAssembler) { DatePrototypeGetUTCDayAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
    pub unsafe fn DatePrototypeGetUTCFullYear(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
        rt::object!(assembler = DatePrototypeGetUTCFullYearAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCFullYear".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            181,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCFullYear);
        DatePrototypeGetUTCFullYearAssembler::generate_date_prototype_get_utc_full_year_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCFullYearAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCFullYearAssembler {
    pub unsafe fn generate_date_prototype_get_utc_full_year_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1133_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1077_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::YearUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCFullYearAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCFullYearAssembler) {
        DatePrototypeGetUTCFullYearAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutchours
    pub unsafe fn DatePrototypeGetUTCHours(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutchours
        rt::object!(assembler = DatePrototypeGetUTCHoursAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCHours".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            188,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCHours);
        DatePrototypeGetUTCHoursAssembler::generate_date_prototype_get_utc_hours_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCHoursAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCHoursAssembler {
    pub unsafe fn generate_date_prototype_get_utc_hours_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1363_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2000_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::HourUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutchours
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutchours
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCHoursAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCHoursAssembler) { DatePrototypeGetUTCHoursAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
    pub unsafe fn DatePrototypeGetUTCMilliseconds(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
        rt::object!(assembler = DatePrototypeGetUTCMillisecondsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCMilliseconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            195,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::DatePrototypeGetUTCMilliseconds,
        );
        DatePrototypeGetUTCMillisecondsAssembler::generate_date_prototype_get_utc_milliseconds_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMillisecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCMillisecondsAssembler {
    pub unsafe fn generate_date_prototype_get_utc_milliseconds_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1596_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1645_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::MillisecondUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCMillisecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMillisecondsAssembler) {
        DatePrototypeGetUTCMillisecondsAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
    pub unsafe fn DatePrototypeGetUTCMinutes(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
        rt::object!(assembler = DatePrototypeGetUTCMinutesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCMinutes".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            202,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCMinutes);
        DatePrototypeGetUTCMinutesAssembler::generate_date_prototype_get_utc_minutes_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMinutesAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCMinutesAssembler {
    pub unsafe fn generate_date_prototype_get_utc_minutes_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1962_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1148_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::MinuteUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCMinutesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMinutesAssembler) {
        DatePrototypeGetUTCMinutesAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
    pub unsafe fn DatePrototypeGetUTCMonth(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
        rt::object!(assembler = DatePrototypeGetUTCMonthAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCMonth".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            209,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCMonth);
        DatePrototypeGetUTCMonthAssembler::generate_date_prototype_get_utc_month_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMonthAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCMonthAssembler {
    pub unsafe fn generate_date_prototype_get_utc_month_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_420_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_947_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::MonthUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCMonthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMonthAssembler) { DatePrototypeGetUTCMonthAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
    pub unsafe fn DatePrototypeGetUTCSeconds(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
        rt::object!(assembler = DatePrototypeGetUTCSecondsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeGetUTCSeconds".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            216,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeGetUTCSeconds);
        DatePrototypeGetUTCSecondsAssembler::generate_date_prototype_get_utc_seconds_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCSecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeGetUTCSecondsAssembler {
    pub unsafe fn generate_date_prototype_get_utc_seconds_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1166_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1872_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_date_prototype_get_field(
            this as *mut DateBuiltinsAssembler,
            context,
            receiver,
            JSDateFieldIndex::SecondUTC as i32,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCSecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCSecondsAssembler) {
        DatePrototypeGetUTCSecondsAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.valueof
    pub unsafe fn DatePrototypeValueOf(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype.valueof
        rt::object!(assembler = DatePrototypeValueOfAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeValueOf".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            223,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::DatePrototypeValueOf);
        DatePrototypeValueOfAssembler::generate_date_prototype_value_of_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeValueOfAssembler {
    pub base: DateBuiltinsAssembler,
}

impl DatePrototypeValueOfAssembler {
    pub unsafe fn generate_date_prototype_value_of_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_317_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_479_VALUE.p() }),
        );
        DateBuiltinsAssembler::generate_is_date_check(this as *mut DateBuiltinsAssembler, context, receiver);
        let date_receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_date_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_as_float64_t(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                    offset_of!(JSDate, value) as i32,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateBuiltinsAssembler::destroy(this as *mut DateBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DateBuiltinsAssembler::construct(this as *mut DateBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype.valueof
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype.valueof
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeValueOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeValueOfAssembler) { DatePrototypeValueOfAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
    pub unsafe fn DatePrototypeToPrimitive(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
        rt::object!(assembler = DatePrototypeToPrimitiveAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DatePrototypeToPrimitive".as_ptr(),
            c"../../src/builtins/builtins-date-gen.cc".as_ptr(),
            233,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::DatePrototypeToPrimitive);
        DatePrototypeToPrimitiveAssembler::generate_date_prototype_to_primitive_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeToPrimitiveAssembler {
    pub base: CodeStubAssembler,
}

impl DatePrototypeToPrimitiveAssembler {
    pub unsafe fn generate_date_prototype_to_primitive_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1142_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1695_VALUE.p() }),
        );
        let hint = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::Hint,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_606_VALUE.p() }),
        );
        // Check if the {receiver} is actually a JSReceiver.
        rt::object!(
            receiver_is_invalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(receiver),
            )),
            receiver_is_invalid,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                this as *mut CodeStubAssembler,
                cast_2!(this, receiver),
            )),
            receiver_is_invalid,
            GotoHint::None,
        );
        // Dispatch to the appropriate ordinary_to_primitive builtin.
        rt::object!(
            hint_is_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            hint_is_string = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            hint_is_invalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Fast cases for internalized strings.
        let number_string = TNode::<String>::from_t_node_internalized_string_read_only(
            CodeStubAssembler::number_string_constant(this as *mut CodeStubAssembler),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(hint),
                TNode::<UnionHeapObject>::from_t_node_string(number_string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1981_VALUE.p() }),
            )),
            hint_is_number,
            GotoHint::None,
        );
        let default_string = TNode::<String>::from_t_node_internalized_string_read_only(
            CodeStubAssembler::default_string_constant(this as *mut CodeStubAssembler),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(hint),
                TNode::<UnionHeapObject>::from_t_node_string(default_string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1877_VALUE.p() }),
            )),
            hint_is_string,
            GotoHint::None,
        );
        let string_string = TNode::<String>::from_t_node_internalized_string_read_only(
            CodeStubAssembler::string_string_constant(this as *mut CodeStubAssembler),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(hint),
                TNode::<UnionHeapObject>::from_t_node_string(string_string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1054_VALUE.p() }),
            )),
            hint_is_string,
            GotoHint::None,
        );
        // Slow-case with actual string comparisons.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(hint),
            )),
            hint_is_invalid,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                this as *mut CodeStubAssembler,
                cast_2!(this, hint),
            )),
            hint_is_invalid,
            GotoHint::None,
        );
        let hint_length = CodeStubAssembler::load_string_length_as_word(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::goto_if_string_equal(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
            hint_length,
            number_string,
            hint_is_number,
        );
        CodeStubAssembler::goto_if_string_equal(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
            hint_length,
            default_string,
            hint_is_string,
        );
        CodeStubAssembler::goto_if_string_equal(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                hint,
                rt::EMPTY.as_ptr(),
            )),
            hint_length,
            string_string,
            hint_is_string,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, hint_is_invalid);
        // Use the ordinary_to_primitive builtin to convert to a Number.
        bind!(this, hint_is_number);
        let builtin = Builtins::OrdinaryToPrimitive(OrdinaryToPrimitiveHint::Number);
        let result = CodeAssembler::call_builtin_object::<Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            receiver,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
        // Use the ordinary_to_primitive builtin to convert to a String.
        bind!(this, hint_is_string);
        let builtin = Builtins::OrdinaryToPrimitive(OrdinaryToPrimitiveHint::String);
        let result = CodeAssembler::call_builtin_object::<Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin,
            TNode::<Object>::from_t_node_context(context),
            receiver,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
        // Raise a type_error if the {hint} is invalid.
        bind!(this, hint_is_invalid);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::InvalidHint,
            optional::<TNode<Object>>::from_v_ref(hint),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        // Raise a type_error if the {receiver} is not a JSReceiver instance.
        bind!(this, receiver_is_invalid);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::IncompatibleMethodReceiver,
            optional::<TNode<Object>>::from_v_3::<TNode<String>, String>(CodeAssembler::string_constant(
                &raw mut (*this).base.base_code_assembler,
                c"Date.prototype [ @@toPrimitive ]".as_ptr(),
            )),
            optional::<TNode<Object>>::from_v_ref(receiver),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeToPrimitiveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeToPrimitiveAssembler) { DatePrototypeToPrimitiveAssembler::destroy(this) }
}
