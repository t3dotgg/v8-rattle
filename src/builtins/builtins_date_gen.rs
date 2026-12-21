// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-date-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::builtins::builtins::{Builtins, Generate};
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
    SOURCE_LOCATION_IMPL_1053_VALUE, SOURCE_LOCATION_IMPL_1057_VALUE, SOURCE_LOCATION_IMPL_1131_VALUE,
    SOURCE_LOCATION_IMPL_1221_VALUE, SOURCE_LOCATION_IMPL_1245_VALUE, SOURCE_LOCATION_IMPL_1246_VALUE,
    SOURCE_LOCATION_IMPL_1327_VALUE, SOURCE_LOCATION_IMPL_135_VALUE, SOURCE_LOCATION_IMPL_1434_VALUE,
    SOURCE_LOCATION_IMPL_1528_VALUE, SOURCE_LOCATION_IMPL_1538_VALUE, SOURCE_LOCATION_IMPL_1540_VALUE,
    SOURCE_LOCATION_IMPL_1572_VALUE, SOURCE_LOCATION_IMPL_1583_VALUE, SOURCE_LOCATION_IMPL_1595_VALUE,
    SOURCE_LOCATION_IMPL_1622_VALUE, SOURCE_LOCATION_IMPL_1631_VALUE, SOURCE_LOCATION_IMPL_1703_VALUE,
    SOURCE_LOCATION_IMPL_1714_VALUE, SOURCE_LOCATION_IMPL_1753_VALUE, SOURCE_LOCATION_IMPL_1800_VALUE,
    SOURCE_LOCATION_IMPL_180_VALUE, SOURCE_LOCATION_IMPL_1812_VALUE, SOURCE_LOCATION_IMPL_1886_VALUE,
    SOURCE_LOCATION_IMPL_1910_VALUE, SOURCE_LOCATION_IMPL_1964_VALUE, SOURCE_LOCATION_IMPL_1965_VALUE,
    SOURCE_LOCATION_IMPL_1986_VALUE, SOURCE_LOCATION_IMPL_2074_VALUE, SOURCE_LOCATION_IMPL_2079_VALUE,
    SOURCE_LOCATION_IMPL_216_VALUE, SOURCE_LOCATION_IMPL_222_VALUE, SOURCE_LOCATION_IMPL_227_VALUE,
    SOURCE_LOCATION_IMPL_276_VALUE, SOURCE_LOCATION_IMPL_34_VALUE, SOURCE_LOCATION_IMPL_358_VALUE,
    SOURCE_LOCATION_IMPL_370_VALUE, SOURCE_LOCATION_IMPL_596_VALUE, SOURCE_LOCATION_IMPL_624_VALUE,
    SOURCE_LOCATION_IMPL_648_VALUE, SOURCE_LOCATION_IMPL_659_VALUE, SOURCE_LOCATION_IMPL_709_VALUE,
    SOURCE_LOCATION_IMPL_751_VALUE, SOURCE_LOCATION_IMPL_760_VALUE, SOURCE_LOCATION_IMPL_932_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Float64T, MachineTypeOfObject, TNode};
use crate::src::common::globals::{BranchHint, GotoHint, OrdinaryToPrimitiveHint, TAGGED_SIZE};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, cast,
};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::{JSDate, JSDateFieldIndex};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// ES6 section 20.3 Date Objects

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DateBuiltinsAssembler, base: CodeStubAssembler);

impl DateBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub unsafe fn generate_is_date_check(&self, context: TNode<Context>, receiver: TNode<Object>) {
        rt::object!(
            ok = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            receiver_not_date =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver))),
            receiver_not_date,
            GotoHint::None,
        );
        let receiver_instance_type = self.load_instance_type(cast!(self, receiver, Object, HeapObject));
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_DATE_TYPE as i32,
            )),
            ok,
            receiver_not_date,
            BranchHint::None,
        );
        // Raise a type_error if the receiver is not a date.
        self.bind(receiver_not_date);
        self.throw_type_error(context, MessageTemplate::NotDateObject, Ptr::null(), Ptr::null());
        self.bind(ok);
    }

    pub unsafe fn generate_date_prototype_get_field(
        &self,
        context: TNode<Context>,
        receiver: TNode<Object>,
        field_index: i32,
    ) {
        self.generate_is_date_check(context, receiver);
        let date_receiver = cast!(self, receiver, Object, JSDate);
        // Load the specified date field, falling back to the runtime as necessary.
        if field_index < JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32 {
            rt::object!(
                stamp_mismatch =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let date_cache_stamp = self
                .load::<Object, MachineTypeOfObject>(self.isolate_field(IsolateFieldId::DateCacheStamp).to_node_ptr());
            let cache_stamp = self.load_object_field(
                TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                offset_of!(JSDate, cache_stamp) as i32,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_not_equal(
                    TNode::from_t_node_object(date_cache_stamp),
                    TNode::from_t_node_object(cache_stamp),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1327_VALUE.p() }),
                )),
                stamp_mismatch,
                GotoHint::None,
            );
            self.return_(self.load_object_field(
                TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                (offset_of!(JSDate, year) as i32).wrapping_add(field_index.wrapping_mul(TAGGED_SIZE)),
            ));
            self.bind(stamp_mismatch);
        }
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address_with_isolate(self.isolate()));
        let field_index_smi = self.smi_constant_i32(field_index);
        let function = self.external_constant(ExternalReference::get_date_field_function());
        let result = cast!(
            self,
            self.call_c_function_with_3_cargs::<ExternalReference, JSDate, Smi>(
                function.to_node_ptr(),
                optional_3::from_value(MachineType::AnyTagged()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr
                ),
                make_pair::<MachineType, Ptr<TNode<JSDate>>, _, _, MachineType, TNode<JSDate>>(
                    MachineType::AnyTagged(),
                    date_receiver
                ),
                make_pair::<MachineType, Ptr<TNode<Smi>>, _, _, MachineType, TNode<Smi>>(
                    MachineType::AnyTagged(),
                    field_index_smi
                )
            ),
            Object
        );
        if field_index == JSDateFieldIndex::TimezoneOffset as i32 {
            // The offset comes back in milliseconds because the C function runs under
            // DisallowGarbageCollection and cannot allocate the HeapNumber that a
            // fractional-minute offset needs. Divide here instead. The cached path
            // above would skip this, so the field must be uncached.
            const { assert!(JSDateFieldIndex::TimezoneOffset as i32 >= JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32) };
            rt::object!(
                if_nan = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result))),
                if_nan,
                GotoHint::None,
            );
            let offset_ms = cast!(self, result, Object, Smi);
            self.return_(TNode::from_t_node_number(self.change_float64_to_tagged(
                self.float64_div(self.smi_to_float64(offset_ms), self.float64_constant(DateCache::MS_PER_MIN as f64)),
            )));
            self.bind(if_nan);
        }
        self.return_(result);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getdate
    pub unsafe fn DatePrototypeGetDate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getdate
        rt::object!(assembler = DatePrototypeGetDateAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetDate".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            94,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetDate);
        assembler.generate_date_prototype_get_date_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetDateAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetDateAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetDateAssembler {
    pub unsafe fn generate_date_prototype_get_date_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1910_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_276_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Day as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getdate
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_79,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getdate
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetDateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetDateAssembler) { DatePrototypeGetDateAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getday
    pub unsafe fn DatePrototypeGetDay(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getday
        rt::object!(assembler = DatePrototypeGetDayAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetDay".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            101,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetDay);
        assembler.generate_date_prototype_get_day_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetDayAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetDayAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetDayAssembler {
    pub unsafe fn generate_date_prototype_get_day_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2079_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1245_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Weekday as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getday
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_80,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getday
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetDayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetDayAssembler) { DatePrototypeGetDayAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    pub unsafe fn DatePrototypeGetFullYear(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getfullyear
        rt::object!(assembler = DatePrototypeGetFullYearAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetFullYear".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            108,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetFullYear);
        assembler.generate_date_prototype_get_full_year_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetFullYearAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetFullYearAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetFullYearAssembler {
    pub unsafe fn generate_date_prototype_get_full_year_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_760_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1812_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Year as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_81,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getfullyear
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetFullYearAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetFullYearAssembler) {
        DatePrototypeGetFullYearAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.gethours
    pub unsafe fn DatePrototypeGetHours(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.gethours
        rt::object!(assembler = DatePrototypeGetHoursAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetHours".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            115,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetHours);
        assembler.generate_date_prototype_get_hours_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetHoursAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetHoursAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetHoursAssembler {
    pub unsafe fn generate_date_prototype_get_hours_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1986_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_222_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Hour as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.gethours
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_82,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.gethours
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetHoursAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetHoursAssembler) { DatePrototypeGetHoursAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
    pub unsafe fn DatePrototypeGetMilliseconds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
        rt::object!(assembler = DatePrototypeGetMillisecondsAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetMilliseconds".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            122,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetMilliseconds);
        assembler.generate_date_prototype_get_milliseconds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMillisecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetMillisecondsAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetMillisecondsAssembler {
    pub unsafe fn generate_date_prototype_get_milliseconds_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_751_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2074_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Millisecond as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_83,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getmilliseconds
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetMillisecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMillisecondsAssembler) {
        DatePrototypeGetMillisecondsAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getminutes
    pub unsafe fn DatePrototypeGetMinutes(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getminutes
        rt::object!(assembler = DatePrototypeGetMinutesAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetMinutes".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            129,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetMinutes);
        assembler.generate_date_prototype_get_minutes_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMinutesAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetMinutesAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetMinutesAssembler {
    pub unsafe fn generate_date_prototype_get_minutes_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1131_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_932_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Minute as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getminutes
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_84,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getminutes
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetMinutesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMinutesAssembler) { DatePrototypeGetMinutesAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getmonth
    pub unsafe fn DatePrototypeGetMonth(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getmonth
        rt::object!(assembler = DatePrototypeGetMonthAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetMonth".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            136,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetMonth);
        assembler.generate_date_prototype_get_month_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetMonthAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetMonthAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetMonthAssembler {
    pub unsafe fn generate_date_prototype_get_month_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1434_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1800_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Month as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getmonth
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_85,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getmonth
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetMonthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetMonthAssembler) { DatePrototypeGetMonthAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getseconds
    pub unsafe fn DatePrototypeGetSeconds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getseconds
        rt::object!(assembler = DatePrototypeGetSecondsAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetSeconds".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            143,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetSeconds);
        assembler.generate_date_prototype_get_seconds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetSecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetSecondsAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetSecondsAssembler {
    pub unsafe fn generate_date_prototype_get_seconds_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1595_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1572_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::Second as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_86,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getseconds
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetSecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetSecondsAssembler) { DatePrototypeGetSecondsAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.gettime
    pub unsafe fn DatePrototypeGetTime(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.gettime
        rt::object!(assembler = DatePrototypeGetTimeAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetTime".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            150,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetTime);
        assembler.generate_date_prototype_get_time_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetTimeAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetTimeAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetTimeAssembler {
    pub unsafe fn generate_date_prototype_get_time_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1965_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1246_VALUE.p() }),
        );
        self.generate_is_date_check(context, receiver);
        let date_receiver = cast!(self, receiver, Object, JSDate);
        self.return_(TNode::from_t_node_number(self.change_float64_to_tagged(
            self.load_object_field_as_2::<Float64T>(
                TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                offset_of!(JSDate, value) as i32,
            ),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.gettime
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_87,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.gettime
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetTimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetTimeAssembler) { DatePrototypeGetTimeAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
    pub unsafe fn DatePrototypeGetTimezoneOffset(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
        rt::object!(assembler = DatePrototypeGetTimezoneOffsetAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetTimezoneOffset".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            160,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetTimezoneOffset);
        assembler.generate_date_prototype_get_timezone_offset_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetTimezoneOffsetAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetTimezoneOffsetAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetTimezoneOffsetAssembler {
    pub unsafe fn generate_date_prototype_get_timezone_offset_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1964_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1622_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::TimezoneOffset as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_88,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.gettimezoneoffset
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetTimezoneOffsetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetTimezoneOffsetAssembler) {
        DatePrototypeGetTimezoneOffsetAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcdate
    pub unsafe fn DatePrototypeGetUTCDate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcdate
        rt::object!(assembler = DatePrototypeGetUTCDateAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCDate".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            167,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCDate);
        assembler.generate_date_prototype_get_utc_date_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCDateAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCDateAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCDateAssembler {
    pub unsafe fn generate_date_prototype_get_utc_date_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_648_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_216_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::DayUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcdate
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_89,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcdate
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCDateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCDateAssembler) { DatePrototypeGetUTCDateAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcday
    pub unsafe fn DatePrototypeGetUTCDay(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcday
        rt::object!(assembler = DatePrototypeGetUTCDayAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCDay".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            174,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCDay);
        assembler.generate_date_prototype_get_utc_day_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCDayAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCDayAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCDayAssembler {
    pub unsafe fn generate_date_prototype_get_utc_day_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_659_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1528_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::WeekdayUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcday
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_90,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcday
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCDayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCDayAssembler) { DatePrototypeGetUTCDayAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
    pub unsafe fn DatePrototypeGetUTCFullYear(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
        rt::object!(assembler = DatePrototypeGetUTCFullYearAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCFullYear".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            181,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCFullYear);
        assembler.generate_date_prototype_get_utc_full_year_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCFullYearAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCFullYearAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCFullYearAssembler {
    pub unsafe fn generate_date_prototype_get_utc_full_year_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1057_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1583_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::YearUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_91,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcfullyear
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCFullYearAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCFullYearAssembler) {
        DatePrototypeGetUTCFullYearAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutchours
    pub unsafe fn DatePrototypeGetUTCHours(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutchours
        rt::object!(assembler = DatePrototypeGetUTCHoursAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCHours".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            188,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCHours);
        assembler.generate_date_prototype_get_utc_hours_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCHoursAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCHoursAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCHoursAssembler {
    pub unsafe fn generate_date_prototype_get_utc_hours_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_180_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1538_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::HourUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutchours
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_92,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutchours
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCHoursAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCHoursAssembler) {
        DatePrototypeGetUTCHoursAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
    pub unsafe fn DatePrototypeGetUTCMilliseconds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
        rt::object!(assembler = DatePrototypeGetUTCMillisecondsAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCMilliseconds".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            195,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCMilliseconds);
        assembler.generate_date_prototype_get_utc_milliseconds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMillisecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCMillisecondsAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCMillisecondsAssembler {
    pub unsafe fn generate_date_prototype_get_utc_milliseconds_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1540_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1053_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::MillisecondUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_93,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmilliseconds
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCMillisecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMillisecondsAssembler) {
        DatePrototypeGetUTCMillisecondsAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
    pub unsafe fn DatePrototypeGetUTCMinutes(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
        rt::object!(assembler = DatePrototypeGetUTCMinutesAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCMinutes".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            202,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCMinutes);
        assembler.generate_date_prototype_get_utc_minutes_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMinutesAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCMinutesAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCMinutesAssembler {
    pub unsafe fn generate_date_prototype_get_utc_minutes_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_135_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_596_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::MinuteUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_94,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcminutes
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCMinutesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMinutesAssembler) {
        DatePrototypeGetUTCMinutesAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
    pub unsafe fn DatePrototypeGetUTCMonth(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
        rt::object!(assembler = DatePrototypeGetUTCMonthAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCMonth".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            209,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCMonth);
        assembler.generate_date_prototype_get_utc_month_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCMonthAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCMonthAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCMonthAssembler {
    pub unsafe fn generate_date_prototype_get_utc_month_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1886_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1631_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::MonthUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_95,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcmonth
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCMonthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCMonthAssembler) {
        DatePrototypeGetUTCMonthAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
    pub unsafe fn DatePrototypeGetUTCSeconds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
        rt::object!(assembler = DatePrototypeGetUTCSecondsAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeGetUTCSeconds".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            216,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeGetUTCSeconds);
        assembler.generate_date_prototype_get_utc_seconds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeGetUTCSecondsAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeGetUTCSecondsAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeGetUTCSecondsAssembler {
    pub unsafe fn generate_date_prototype_get_utc_seconds_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_624_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1221_VALUE.p() }),
        );
        self.generate_date_prototype_get_field(context, receiver, JSDateFieldIndex::SecondUTC as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_96,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.getutcseconds
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeGetUTCSecondsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeGetUTCSecondsAssembler) {
        DatePrototypeGetUTCSecondsAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype.valueof
    pub unsafe fn DatePrototypeValueOf(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype.valueof
        rt::object!(assembler = DatePrototypeValueOfAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeValueOf".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            223,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeValueOf);
        assembler.generate_date_prototype_value_of_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeValueOfAssembler {
    pub base: DateBuiltinsAssembler,
}

rt::derives!(DatePrototypeValueOfAssembler, base: DateBuiltinsAssembler);

impl DatePrototypeValueOfAssembler {
    pub unsafe fn generate_date_prototype_value_of_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_34_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_358_VALUE.p() }),
        );
        self.generate_is_date_check(context, receiver);
        let date_receiver = cast!(self, receiver, Object, JSDate);
        self.return_(TNode::from_t_node_number(self.change_float64_to_tagged(
            self.load_object_field_as_2::<Float64T>(
                TNode::<HeapObject>::from_t_node_js_date(date_receiver),
                offset_of!(JSDate, value) as i32,
            ),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DateBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype.valueof
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_97,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype.valueof
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeValueOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeValueOfAssembler) { DatePrototypeValueOfAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
    pub unsafe fn DatePrototypeToPrimitive(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
        rt::object!(assembler = DatePrototypeToPrimitiveAssembler::construct(state));
        state.set_initial_debug_information(
            c"DatePrototypeToPrimitive".p(),
            c"../../src/builtins/builtins-date-gen.cc".p(),
            233,
        );
        assembler.emit_builtin_prolog(builtin::DatePrototypeToPrimitive);
        assembler.generate_date_prototype_to_primitive_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DatePrototypeToPrimitiveAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DatePrototypeToPrimitiveAssembler, base: CodeStubAssembler);

impl DatePrototypeToPrimitiveAssembler {
    pub unsafe fn generate_date_prototype_to_primitive_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_370_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_709_VALUE.p() }),
        );
        let hint = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22::Hint,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1714_VALUE.p() }),
        );
        // Check if the {receiver} is actually a JSReceiver.
        rt::object!(
            receiver_is_invalid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver))),
            receiver_is_invalid,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive(cast!(self, receiver, Object, HeapObject))),
            receiver_is_invalid,
            GotoHint::None,
        );
        // Dispatch to the appropriate ordinary_to_primitive builtin.
        rt::object!(
            hint_is_number =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            hint_is_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            hint_is_invalid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Fast cases for internalized strings.
        let number_string = TNode::<String>::from_t_node_internalized_string_read_only(self.number_string_constant());
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(hint),
                TNode::from_t_node_string(number_string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_227_VALUE.p() }),
            )),
            hint_is_number,
            GotoHint::None,
        );
        let default_string = TNode::<String>::from_t_node_internalized_string_read_only(self.default_string_constant());
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(hint),
                TNode::from_t_node_string(default_string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1703_VALUE.p() }),
            )),
            hint_is_string,
            GotoHint::None,
        );
        let string_string = TNode::<String>::from_t_node_internalized_string_read_only(self.string_string_constant());
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(hint),
                TNode::from_t_node_string(string_string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1753_VALUE.p() }),
            )),
            hint_is_string,
            GotoHint::None,
        );
        // Slow-case with actual string comparisons.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(hint))),
            hint_is_invalid,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_string(cast!(self, hint, Object, HeapObject))),
            hint_is_invalid,
            GotoHint::None,
        );
        let hint_length = self.load_string_length_as_word(cast!(self, hint, Object, String));
        self.goto_if_string_equal(cast!(self, hint, Object, String), hint_length, number_string, hint_is_number);
        self.goto_if_string_equal(cast!(self, hint, Object, String), hint_length, default_string, hint_is_string);
        self.goto_if_string_equal(cast!(self, hint, Object, String), hint_length, string_string, hint_is_string);
        self.goto(hint_is_invalid);
        // Use the ordinary_to_primitive builtin to convert to a Number.
        self.bind(hint_is_number);
        let builtin = Builtins::OrdinaryToPrimitive(OrdinaryToPrimitiveHint::Number);
        let result =
            self.call_builtin_with_arg::<Object, Object>(builtin, TNode::from_t_node_context(context), receiver);
        self.return_(result);
        // Use the ordinary_to_primitive builtin to convert to a String.
        self.bind(hint_is_string);
        let builtin = Builtins::OrdinaryToPrimitive(OrdinaryToPrimitiveHint::String);
        let result =
            self.call_builtin_with_arg::<Object, Object>(builtin, TNode::from_t_node_context(context), receiver);
        self.return_(result);
        // Raise a type_error if the {hint} is invalid.
        self.bind(hint_is_invalid);
        self.throw_type_error_object(
            context,
            MessageTemplate::InvalidHint,
            optional_3::from_value_2(hint),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        // Raise a type_error if the {receiver} is not a JSReceiver instance.
        self.bind(receiver_is_invalid);
        self.throw_type_error_object(
            context,
            MessageTemplate::IncompatibleMethodReceiver,
            optional_3::from_value_3::<_, String>(self.string_constant(c"Date.prototype [ @@toPrimitive ]".p())),
            optional_3::from_value_2(receiver),
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_22,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-date.prototype-@@toprimitive
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for DatePrototypeToPrimitiveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DatePrototypeToPrimitiveAssembler) {
        DatePrototypeToPrimitiveAssembler::destroy(&*this)
    }
}
