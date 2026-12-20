// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-compiler.cc

use crate::builtin_definitions::builtin;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::baseline::baseline_compiler;
use crate::src::baseline::baseline_assembler::BaselineAssembler;
use crate::src::baseline::baseline_compiler::{
    ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0,
    ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1,
    ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2,
    ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3,
    ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4, ArgumentSettingHelperCallTrampolineDescriptor0,
    ArgumentSettingHelperCallTrampolineDescriptor1, ArgumentSettingHelperCallWithSpreadBaselineDescriptor1,
    ArgumentSettingHelperCallWithSpreadBaselineDescriptor2, ArgumentSettingHelperConstructBaselineDescriptor0,
    ArgumentSettingHelperConstructBaselineDescriptor1, ArgumentSettingHelperConstructBaselineDescriptor2,
    ArgumentSettingHelperConstructBaselineDescriptor3, ArgumentSettingHelperConstructWithSpreadBaselineDescriptor1,
    ArgumentSettingHelperFastNewClosureBaselineDescriptor, ArgumentSettingHelperForInNextDescriptor0,
    ArgumentSettingHelperForInNextDescriptor1, ArgumentSettingHelperGetTemplateObjectDescriptor0,
    ArgumentSettingHelperGetTemplateObjectDescriptor1, ArgumentSettingHelperIsRegister_2,
    ArgumentSettingHelperLoadBaselineDescriptor0, ArgumentSettingHelperLoadBaselineDescriptor1,
    ArgumentSettingHelperLoadGlobalBaselineDescriptor, ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1,
    ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2, ArgumentSettingHelperLookupBaselineDescriptor,
    ArgumentSettingHelperNoIsRegister, ArgumentSettingHelperStoreBaselineDescriptorName,
    ArgumentSettingHelperStoreGlobalBaselineDescriptor, ArgumentSettingHelper_2, ArgumentSettingHelper_3,
    BaselineCompiler, BytecodeOffsetTableBuilder, VisitAddClosure, VisitAddSmiClosure, VisitBitwiseAndClosure,
    VisitBitwiseAndSmiClosure, VisitBitwiseOrClosure, VisitBitwiseOrSmiClosure, VisitBitwiseXorClosure,
    VisitBitwiseXorSmiClosure, VisitDivClosure, VisitDivSmiClosure, VisitModClosure, VisitModSmiClosure,
    VisitMulClosure, VisitMulSmiClosure, VisitShiftLeftClosure, VisitShiftLeftSmiClosure, VisitShiftRightClosure,
    VisitShiftRightLogicalClosure, VisitShiftRightLogicalSmiClosure, VisitShiftRightSmiClosure, VisitSubClosure,
    VisitSubSmiClosure, check_args_baseline_assembler_2, check_setting_doesnt_clobber_2,
    check_setting_doesnt_clobber_3, check_setting_doesnt_clobber_register, check_setting_doesnt_clobber_register_2,
};
use crate::src::baseline::x64::baseline_assembler_x64::PushHelperRegisterList;
use crate::src::codegen::interface_descriptors::{
    BaselineLeaveFrameDescriptor, BaselineOutOfLinePrologueDescriptor, CallInterfaceDescriptor,
    CallTrampolineDescriptor, CallWithSpreadBaselineDescriptor, ConstructBaselineDescriptor,
    ConstructWithSpreadBaselineDescriptor, LoadBaselineDescriptor, LoadGlobalBaselineDescriptor,
    LoadWithReceiverBaselineDescriptor, LookupBaselineDescriptor, NO_CONTEXT, OnStackReplacementDescriptor,
    StaticCallInterfaceDescriptor, StoreBaselineDescriptor, StoreGlobalBaselineDescriptor,
};
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::assembler_x64::Operand;
use crate::src::codegen::x64::register_x64::CONTEXT_REGISTER;
use crate::src::common::globals::AllocationType;
use crate::src::common::operation::Operation;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::gen_::intl_wasm::interface_descriptors::{
    FastNewClosureBaselineDescriptor, ForInNextDescriptor, GetTemplateObjectDescriptor,
};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::memcopy::mem_copy;

impl BytecodeOffsetTableBuilder {
    pub unsafe fn to_bytecode_offset_table(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<TrustedByteArray> {
        if vector::<u8, allocator<u8>>::empty(&raw const (*this).bytes) {
            return FactoryBase::<LocalFactory>::empty_trusted_byte_array::<LocalIsolate, LocalHeap>(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            );
        }
        let bytes_size = vector::<u8, allocator<u8>>::size(&raw const (*this).bytes) as u32;
        let table = FactoryBase::<LocalFactory>::new_trusted_byte_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            bytes_size,
            AllocationType::Trusted,
        );
        mem_copy(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                table.arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
            ) as *mut rt::c_void,
            vector::<u8, allocator<u8>>::data_mut(&raw mut (*this).bytes) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }
}

pub unsafe fn check_args(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: register_x64::Register,
    args_4: u32,
    args_5: Register,
    args_6: TaggedTaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
}

pub unsafe fn check_setting_doesnt_clobber(target: register_x64::Register) {}

pub unsafe fn check_setting_doesnt_clobber_u32(
    target: register_x64::Register,
    args: register_x64::Register,
    args_2: u32,
    args_3: Register,
    args_4: TaggedTaggedIndex,
    args_5: RootIndex,
    args_6: RegisterList,
) {
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0 {
    pub _empty: u8,
}

impl ArgumentSettingHelperIsRegister_2<BaselineLeaveFrameDescriptor, 0, i32, i32> {
    #[inline]
    pub unsafe fn set_0(masm: *mut BaselineAssembler, arg: i32, args: i32) {
        let target = StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber_2::<i32>(target, args);
        BaselineAssembler::move_i32(masm, target, arg);
        ArgumentSettingHelper_2::<BaselineLeaveFrameDescriptor, 1, i32>::set_2(masm, args);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor0 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_2: register_x64::Register,
        args_3: i32,
        args_4: register_x64::Register,
        args_5: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(0);
        check_setting_doesnt_clobber_3::<
            register_x64::Register,
            register_x64::Register,
            i32,
            register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1::set(masm, args, args_2, args_3, args_4, args_5);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor1 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: register_x64::Register,
        args_2: i32,
        args_3: register_x64::Register,
        args_4: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(1);
        check_setting_doesnt_clobber_register::<
            register_x64::Register,
            i32,
            register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_2, args_3, args_4);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2::set_2(masm, args, args_2, args_3, args_4);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor2 {
    #[inline]
    pub unsafe fn set_2(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: i32,
        args_2: register_x64::Register,
        args_3: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(2);
        check_setting_doesnt_clobber_register_2::<i32, register_x64::Register, Handle<BytecodeArray>>(
            target, args, args_2, args_3,
        );
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3::set(masm, args, args_2, args_3);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor3 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: i32,
        args: register_x64::Register,
        args_2: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(3);
        baseline_compiler::check_setting_doesnt_clobber::<register_x64::Register, Handle<BytecodeArray>>(
            target, args, args_2,
        );
        BaselineAssembler::move_i32(masm, target, arg);
        ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4::set_4(masm, args, args_2);
    }
}

impl ArgumentSettingHelperBaselineOutOfLinePrologueDescriptor4 {
    #[inline]
    pub unsafe fn set_4(masm: *mut BaselineAssembler, arg: register_x64::Register, args: Handle<BytecodeArray>) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(4);
        check_setting_doesnt_clobber_2::<Handle<BytecodeArray>>(target, args);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelper_2::<BaselineOutOfLinePrologueDescriptor, 5, Handle<BytecodeArray>>::set_5(masm, args);
    }
}

impl ArgumentSettingHelper_2<BaselineOutOfLinePrologueDescriptor, 5, Handle<BytecodeArray>> {
    #[inline]
    pub unsafe fn set_5(masm: *mut BaselineAssembler, arg: Handle<BytecodeArray>) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::get_register_parameter_baseline_out_of_line_prologue_descriptor(5);
        check_setting_doesnt_clobber(target);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<BytecodeArray>(arg));
    }
}

impl ArgumentSettingHelperCallTrampolineDescriptor0 {
    #[inline]
    pub unsafe fn set_0(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: u32,
        args_2: RootIndex,
        args_3: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber_register_2::<u32, RootIndex, RegisterList>(target, args, args_2, args_3);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperCallTrampolineDescriptor1::set(masm, args, args_2, args_3);
    }
}

impl ArgumentSettingHelperCallTrampolineDescriptor1 {
    #[inline]
    pub unsafe fn set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex, args_2: RegisterList) {
        let target = StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::get_register_parameter_i32_3(1);
        baseline_compiler::check_setting_doesnt_clobber::<RootIndex, RegisterList>(target, args, args_2);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperNoIsRegister::<CallTrampolineDescriptor, 2, RootIndex, RegisterList>::set::<
            { CallTrampolineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            PushHelperRegisterList,
        >(masm, args, args_2);
    }
}

impl ArgumentSettingHelperCallWithSpreadBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set_1(masm: *mut BaselineAssembler, arg: u32, args: Register, args_2: u32, args_3: RegisterList) {
        let target = StaticCallInterfaceDescriptor::<CallWithSpreadBaselineDescriptor>::get_register_parameter(1);
        check_setting_doesnt_clobber_register_2::<Register, u32, RegisterList>(target, args, args_2, args_3);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperCallWithSpreadBaselineDescriptor2::set::<
            3,
            ArgumentSettingHelper_3<CallWithSpreadBaselineDescriptor, 4, RegisterList>,
            { CallWithSpreadBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            PushHelperRegisterList,
        >(masm, args, args_2, args_3);
    }
}

impl ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_2: u32,
        args_3: Register,
        args_4: TaggedTaggedIndex,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_u32(target, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperConstructWithSpreadBaselineDescriptor1::set::<2, 3>(
            masm, args, args_2, args_3, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: register_x64::Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(0);
        check_setting_doesnt_clobber_3::<register_x64::Register, u32, u32, RootIndex, RegisterList>(
            target, args, args_2, args_3, args_4, args_5,
        );
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperConstructBaselineDescriptor1::set(masm, args, args_2, args_3, args_4, args_5);
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: u32,
        args_2: u32,
        args_3: RootIndex,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(1);
        check_setting_doesnt_clobber_register::<u32, u32, RootIndex, RegisterList>(
            target, args, args_2, args_3, args_4,
        );
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperConstructBaselineDescriptor2::set_2(masm, args, args_2, args_3, args_4);
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor2 {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: u32, args: u32, args_2: RootIndex, args_3: RegisterList) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(2);
        check_setting_doesnt_clobber_register_2::<u32, RootIndex, RegisterList>(target, args, args_2, args_3);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperConstructBaselineDescriptor3::set(masm, args, args_2, args_3);
    }
}

impl ArgumentSettingHelperConstructBaselineDescriptor3 {
    #[inline]
    pub unsafe fn set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex, args_2: RegisterList) {
        let target = StaticCallInterfaceDescriptor::<ConstructBaselineDescriptor>::get_register_parameter_i32_5(3);
        baseline_compiler::check_setting_doesnt_clobber::<RootIndex, RegisterList>(target, args, args_2);
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperNoIsRegister::<ConstructBaselineDescriptor, 4, RootIndex, RegisterList>::set::<
            { ConstructBaselineDescriptor::STACK_ARGUMENT_ORDER as i32 },
            PushHelperRegisterList,
        >(masm, args, args_2);
    }
}

impl ArgumentSettingHelperForInNextDescriptor0 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_3::<Register, Register, Register, Register, Operand>(
            target, args, args_2, args_3, args_4, args_5,
        );
        BaselineAssembler::move_i32(masm, target, arg as i32);
        ArgumentSettingHelperForInNextDescriptor1::set::<2, ()>(masm, args, args_2, args_3, args_4, args_5);
    }
}

impl ArgumentSettingHelperGetTemplateObjectDescriptor0 {
    #[inline]
    pub unsafe fn set_0(
        masm: *mut BaselineAssembler,
        arg: Handle<SharedFunctionInfo>,
        args: Handle<HeapObject>,
        args_2: u32,
        args_3: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::get_register_parameter(0);
        check_setting_doesnt_clobber_register_2::<Handle<HeapObject>, u32, Operand>(target, args, args_2, args_3);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<SharedFunctionInfo>(arg));
        ArgumentSettingHelperGetTemplateObjectDescriptor1::set::<
            2,
            ArgumentSettingHelper_2<GetTemplateObjectDescriptor, 3, Operand>,
            0,
            (),
        >(masm, args, args_2, args_3);
    }
}

impl ArgumentSettingHelperLoadBaselineDescriptor0 {
    #[inline]
    pub unsafe fn set(masm: *mut BaselineAssembler, arg: Register, args: Handle<Name>, args_2: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::get_register_parameter_i32_4(0);
        baseline_compiler::check_setting_doesnt_clobber::<Handle<Name>, TaggedTaggedIndex>(target, args, args_2);
        BaselineAssembler::move_(masm, target, arg);
        ArgumentSettingHelperLoadBaselineDescriptor1::set_1(masm, args, args_2);
    }
}

impl ArgumentSettingHelperLoadBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set_1(masm: *mut BaselineAssembler, arg: Handle<Name>, args: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::get_register_parameter_i32_4(1);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelper_2::<LoadBaselineDescriptor, 2, TaggedTaggedIndex>::set_2(masm, args);
    }
}

impl ArgumentSettingHelperLoadGlobalBaselineDescriptor {
    #[inline]
    pub unsafe fn set_0(masm: *mut BaselineAssembler, arg: Handle<Name>, args: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<LoadGlobalBaselineDescriptor>::get_register_parameter_i32_3(0);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelper_2::<LoadGlobalBaselineDescriptor, 1, TaggedTaggedIndex>::set_2(masm, args);
    }
}

impl ArgumentSettingHelperLoadWithReceiverBaselineDescriptor1 {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: register_x64::Register,
        args: Handle<Name>,
        args_2: TaggedTaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::get_register_parameter_i32_2(1);
        baseline_compiler::check_setting_doesnt_clobber::<Handle<Name>, TaggedTaggedIndex>(target, args, args_2);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2::set_2(masm, args, args_2);
    }
}

impl ArgumentSettingHelperLoadWithReceiverBaselineDescriptor2 {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: Handle<Name>, args: TaggedTaggedIndex) {
        let target =
            StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::get_register_parameter_i32_2(2);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelper_2::<LoadWithReceiverBaselineDescriptor, 3, TaggedTaggedIndex>::set_tagged_index(
            masm, args,
        );
    }
}

impl ArgumentSettingHelperLookupBaselineDescriptor {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: TaggedTaggedIndex,
        args_2: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LookupBaselineDescriptor>::get_register_parameter(0);
        baseline_compiler::check_setting_doesnt_clobber::<TaggedTaggedIndex, TaggedTaggedIndex>(target, args, args_2);
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperIsRegister_2::<LookupBaselineDescriptor, 1, TaggedTaggedIndex, TaggedTaggedIndex>::set::<
            ArgumentSettingHelper_2<LookupBaselineDescriptor, 2, TaggedTaggedIndex>,
            0,
            (),
        >(masm, args, args_2);
    }
}

impl ArgumentSettingHelperStoreBaselineDescriptorName {
    #[inline]
    pub unsafe fn set_1(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: register_x64::Register,
        args_2: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::get_register_parameter_i32_2(1);
        baseline_compiler::check_setting_doesnt_clobber::<register_x64::Register, TaggedTaggedIndex>(
            target, args, args_2,
        );
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperIsRegister_2::<StoreBaselineDescriptor, 2, register_x64::Register, TaggedTaggedIndex>::set_2(masm, args, args_2);
    }
}

impl ArgumentSettingHelperIsRegister_2<StoreBaselineDescriptor, 2, register_x64::Register, TaggedTaggedIndex> {
    #[inline]
    pub unsafe fn set_2(masm: *mut BaselineAssembler, arg: register_x64::Register, args: TaggedTaggedIndex) {
        let target = StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::get_register_parameter_i32_2(2);
        check_setting_doesnt_clobber_2::<TaggedTaggedIndex>(target, args);
        BaselineAssembler::move__2(masm, target, arg);
        ArgumentSettingHelper_2::<StoreBaselineDescriptor, 3, TaggedTaggedIndex>::set_tagged_index(masm, args);
    }
}

impl ArgumentSettingHelperStoreGlobalBaselineDescriptor {
    #[inline]
    pub unsafe fn set(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: register_x64::Register,
        args_2: TaggedTaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::get_register_parameter_i32_4(0);
        baseline_compiler::check_setting_doesnt_clobber::<register_x64::Register, TaggedTaggedIndex>(
            target, args, args_2,
        );
        BaselineAssembler::move_heap_object(masm, target, Handle::<HeapObject>::from_handle::<Name>(arg));
        ArgumentSettingHelperIsRegister_2::<StoreGlobalBaselineDescriptor, 1, register_x64::Register, TaggedTaggedIndex>::set_2(masm, args, args_2);
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_leave_frame(masm: *mut BaselineAssembler, args: i32, args_2: i32) {
    check_args_baseline_assembler_2::<i32, i32>(masm, args, args_2);
    ArgumentSettingHelperIsRegister_2::<BaselineLeaveFrameDescriptor, 0, i32, i32>::set_0(masm, args, args_2);
    if StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::has_context_parameter::<
        { BaselineLeaveFrameDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_baseline_on_stack_replacement(
    masm: *mut BaselineAssembler,
    args: register_x64::Register,
    args_2: register_x64::Register,
) {
    check_args_baseline_assembler_2::<register_x64::Register, register_x64::Register>(masm, args, args_2);
    ArgumentSettingHelperIsRegister_2::<OnStackReplacementDescriptor, 0, register_x64::Register, register_x64::Register>::set_3::<1>(masm, args, args_2);
    if StaticCallInterfaceDescriptor::<OnStackReplacementDescriptor>::has_context_parameter::<{ NO_CONTEXT }>() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_construct_with_spread_baseline(
    masm: *mut BaselineAssembler,
    args: Register,
    args_2: register_x64::Register,
    args_3: u32,
    args_4: Register,
    args_5: TaggedTaggedIndex,
    args_6: RootIndex,
    args_7: RegisterList,
) {
    check_args(masm, args, args_2, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelperConstructWithSpreadBaselineDescriptor0::set(
        masm, args, args_2, args_3, args_4, args_5, args_6, args_7,
    );
    if StaticCallInterfaceDescriptor::<ConstructWithSpreadBaselineDescriptor>::has_context_parameter::<
        { ConstructWithSpreadBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_fast_new_closure_baseline(
    masm: *mut BaselineAssembler,
    args: Handle<SharedFunctionInfo>,
    args_2: register_x64::Register,
) {
    check_args_baseline_assembler_2::<Handle<SharedFunctionInfo>, register_x64::Register>(masm, args, args_2);
    ArgumentSettingHelperFastNewClosureBaselineDescriptor::set_handle::<1>(masm, args, args_2);
    if StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::has_context_parameter::<
        { FastNewClosureBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

pub unsafe fn move_arguments_for_builtin_store_global_ic_baseline(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_2: register_x64::Register,
    args_3: TaggedTaggedIndex,
) {
    baseline_compiler::check_args::<Handle<Name>, register_x64::Register, TaggedTaggedIndex>(
        masm, args, args_2, args_3,
    );
    ArgumentSettingHelperStoreGlobalBaselineDescriptor::set(masm, args, args_2, args_3);
    if StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::has_context_parameter::<
        { StoreGlobalBaselineDescriptor::NO_CONTEXT },
    >() {
        BaselineAssembler::load_context(masm, CallInterfaceDescriptor::context_register());
    }
}

impl BaselineCompiler {
    pub unsafe fn load_constant(this: *mut Self, output: register_x64::Register, operand_index: i32) {
        BaselineAssembler::move_heap_object(
            &raw mut (*this).basm,
            output,
            Self::constant::<HeapObject>(this, operand_index),
        );
    }

    /// Call helpers.
    pub unsafe fn call_builtin_register_register(
        this: *mut Self,
        args: register_x64::Register,
        args_2: register_x64::Register,
    ) {
        move_arguments_for_builtin_baseline_on_stack_replacement(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, builtin::BaselineOnStackReplacement);
    }

    pub unsafe fn call_builtin_u32_construct_with_spread_baseline(
        this: *mut Self,
        args: Register,
        args_2: register_x64::Register,
        args_3: u32,
        args_4: Register,
        args_5: TaggedTaggedIndex,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        move_arguments_for_builtin_construct_with_spread_baseline(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        BaselineAssembler::call_builtin(&raw mut (*this).basm, builtin::ConstructWithSpread_Baseline);
    }

    pub unsafe fn call_builtin_shared_function_info(
        this: *mut Self,
        args: Handle<SharedFunctionInfo>,
        args_2: register_x64::Register,
    ) {
        move_arguments_for_builtin_fast_new_closure_baseline(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, builtin::FastNewClosureBaseline);
    }

    pub unsafe fn call_builtin_tagged_index_register(
        this: *mut Self,
        args: Handle<Name>,
        args_2: register_x64::Register,
        args_3: TaggedTaggedIndex,
    ) {
        move_arguments_for_builtin_store_global_ic_baseline(&raw mut (*this).basm, args, args_2, args_3);
        BaselineAssembler::call_builtin(&raw mut (*this).basm, builtin::StoreGlobalICBaseline);
    }

    pub unsafe fn tail_call_builtin(this: *mut Self, args: i32, args_2: i32) {
        move_arguments_for_builtin_baseline_leave_frame(&raw mut (*this).basm, args, args_2);
        BaselineAssembler::tail_call_builtin(&raw mut (*this).basm, builtin::BaselineLeaveFrame);
    }

    pub unsafe fn call_runtime_2(this: *mut Self, function: FunctionId) {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs = BaselineAssembler::push_2(&raw mut (*this).basm);
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    pub unsafe fn call_runtime_object_boilerplate_description(
        this: *mut Self,
        function: FunctionId,
        args: register_x64::Register,
        args_2: Handle<ObjectBoilerplateDescription>,
        args_3: register_x64::Register,
        args_4: TaggedSmi,
    ) {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs =
            BaselineAssembler::push_object_boilerplate_description(&raw mut (*this).basm, args, args_2, args_3, args_4);
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }

    pub unsafe fn call_runtime_register(
        this: *mut Self,
        function: FunctionId,
        args: Register,
        args_2: Register,
        args_3: register_x64::Register,
        args_4: TaggedSmi,
        args_5: Operand,
        args_6: TaggedTaggedIndex,
    ) {
        BaselineAssembler::load_context(&raw mut (*this).basm, CONTEXT_REGISTER);
        let nargs = BaselineAssembler::push_register_register(
            &raw mut (*this).basm,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        BaselineAssembler::call_runtime(&raw mut (*this).basm, function, nargs);
    }
}

impl VisitAddClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitSubClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitMulClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitDivClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitModClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitBitwiseOrClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitBitwiseXorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitBitwiseAndClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitShiftLeftClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitShiftRightClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitShiftRightLogicalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Register, rhs: register_x64::Register) -> bool { false }
}

impl VisitAddSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation_2::<
            { Operation::Add as u8 },
            { builtin::Add_SignedSmall_Baseline },
            { builtin::AddSmi_Generic_Baseline },
        >((*this).this_, *(*this).feedback_type, *(*this).feedback_index_offset, lhs, rhs)
    }
}

impl VisitSubSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation_2::<
            { Operation::Subtract as u8 },
            { builtin::Subtract_SignedSmall_Baseline },
            { builtin::SubtractSmi_Generic_Baseline },
        >((*this).this_, *(*this).feedback_type, *(*this).feedback_index_offset, lhs, rhs)
    }
}

impl VisitMulSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl VisitDivSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl VisitModSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl VisitBitwiseOrSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<
            { Operation::BitwiseOr as u8 },
            { builtin::BitwiseOr_SignedSmall_Baseline },
            { builtin::BitwiseOrSmi_Generic_Baseline },
        >((*this).this_, *(*this).feedback_type, *(*this).feedback_index_offset, lhs, rhs)
    }
}

impl VisitBitwiseXorSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<
            { Operation::BitwiseXor as u8 },
            { builtin::BitwiseXor_SignedSmall_Baseline },
            { builtin::BitwiseXorSmi_Generic_Baseline },
        >((*this).this_, *(*this).feedback_type, *(*this).feedback_index_offset, lhs, rhs)
    }
}

impl VisitBitwiseAndSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<
            { Operation::BitwiseAnd as u8 },
            { builtin::BitwiseAnd_SignedSmall_Baseline },
            { builtin::BitwiseAndSmi_Generic_Baseline },
        >((*this).this_, *(*this).feedback_type, *(*this).feedback_index_offset, lhs, rhs)
    }
}

impl VisitShiftLeftSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}

impl VisitShiftRightSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool {
        BaselineCompiler::try_emit_inline_smi_binary_operation::<
            { Operation::ShiftRight as u8 },
            { builtin::ShiftRight_SignedSmall_Baseline },
            { builtin::ShiftRightSmi_Generic_Baseline },
        >((*this).this_, *(*this).feedback_type, *(*this).feedback_index_offset, lhs, rhs)
    }
}

impl VisitShiftRightLogicalSmiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: register_x64::Register, rhs: TaggedSmi) -> bool { false }
}
