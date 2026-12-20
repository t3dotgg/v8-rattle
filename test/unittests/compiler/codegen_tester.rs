// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/codegen-tester.cc, test/unittests/compiler/codegen-tester.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::New;
use crate::lib::array::{array, array_0};
use crate::lib::string_view::string_view;
use crate::lib::utility::__empty;
use crate::src::base::logging;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEqImpl, check, check_eq_2, check_gt_2, cmp_eq_impl_i32, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::MachineSignature;
use crate::src::common::globals::ZAP_VALUE;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester;
use crate::test_::common::c_signature::{
    CSignature, machine_type_for_c, machine_type_for_c_bool, machine_type_for_c_f32, machine_type_for_c_f64,
    machine_type_for_c_i16, machine_type_for_c_i32, machine_type_for_c_i32_i32, machine_type_for_c_i8,
    machine_type_for_c_isize, machine_type_for_c_u16, machine_type_for_c_u32, machine_type_for_c_u8,
    machine_type_for_c_usize, machine_type_for_c_void, machine_type_for_c_void_void,
};
use crate::test_::common::call_tester::{CallHelper, VerifyParams_6};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::{atomic_load_store_codegen_unittest, run_native_calls_unittest};
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest::CheckEq;
use crate::test_::unittests::compiler::run_load_store_unittest::{Call, Construct, Return};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester<ReturnType> {
    pub base_call_helper: CallHelper<ReturnType>,
    pub base_raw_machine_assembler: RawMachineAssembler,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub kind: CodeKind,
    pub code: MaybeHandle<Code>,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl RawMachineAssemblerTester<bool> {
    #[inline]
    pub unsafe fn construct_machine_type_machine_type_bool(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<bool>::construct(
            this as *mut CallHelper<bool>,
            isolate,
            CSignature::make_zone(zone, machine_type_for_c_bool(), p, p_2) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<bool>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_zone(zone, machine_type_for_c_bool(), p, p_2) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_BOOL_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<bool>::destroy(this as *mut CallHelper<bool>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn construct_f64(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<f64>::construct(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::make(zone, machine_type_for_c_f64()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<f64>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_f64()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
    ) {
        CallHelper::<f64>::construct(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type_3(
                zone,
                machine_type_for_c_f64(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<f64>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_machine_type_3(
                    zone,
                    machine_type_for_c_f64(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_2(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
    ) {
        CallHelper::<f64>::construct(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type_4(
                zone,
                machine_type_for_c_f64(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<f64>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_machine_type_4(
                    zone,
                    machine_type_for_c_f64(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_3(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
    ) {
        CallHelper::<f64>::construct(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::make_machine_type_machine_type_zone(
                zone,
                machine_type_for_c_f64(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<f64>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_zone(
                    zone,
                    machine_type_for_c_f64(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_f64(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<f64>::construct(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::make_zone(zone, machine_type_for_c_f64(), p, p_2) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<f64>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_zone(zone, machine_type_for_c_f64(), p, p_2) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_f64(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<f64>::construct(
            this as *mut CallHelper<f64>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_f64(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<f64>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c_f64(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<f64>::destroy(this as *mut CallHelper<f64>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<*mut i32> {
    #[inline]
    pub unsafe fn construct_i32_ptr(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<*mut i32>::construct(
            this as *mut CallHelper<*mut i32>,
            isolate,
            CSignature::make(zone, machine_type_for_c_i32()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<*mut i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i32()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_PTR_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<*mut i32>::destroy(this as *mut CallHelper<*mut i32>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn construct_i32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make(zone, machine_type_for_c_i32_i32()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i32_i32()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type_5(
                zone,
                machine_type_for_c_i32_i32(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_machine_type_5(
                    zone,
                    machine_type_for_c_i32_i32(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_2(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type_zone(zone, machine_type_for_c_i32_i32(), p, p_2, p_3, p_4)
                as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_zone(zone, machine_type_for_c_i32_i32(), p, p_2, p_3, p_4)
                    as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_3(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type_machine_type(zone, machine_type_for_c_i32_i32(), p, p_2, p_3)
                as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type(zone, machine_type_for_c_i32_i32(), p, p_2, p_3)
                    as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_i32(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_zone(zone, machine_type_for_c_i32_i32(), p, p_2) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_zone(zone, machine_type_for_c_i32_i32(), p, p_2) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_i32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_i32_i32(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c_i32_i32(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<i32>::destroy(this as *mut CallHelper<i32>); }

    #[inline]
    pub unsafe fn get_code(this: *mut Self) -> DirectHandle<Code> {
        Self::dyn_generate(this);
        DirectHandle::from_handle((*this).code.to_handle_checked())
    }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn construct_isize(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make(zone, machine_type_for_c_isize()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_isize()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
        p_12: MachineType,
        p_13: MachineType,
        p_14: MachineType,
        p_15: MachineType,
        p_16: MachineType,
        p_17: MachineType,
        p_18: MachineType,
        p_19: MachineType,
        p_20: MachineType,
    ) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type(
                zone,
                machine_type_for_c_isize(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
                p_11,
                p_12,
                p_13,
                p_14,
                p_15,
                p_16,
                p_17,
                p_18,
                p_19,
                p_20,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_machine_type(
                    zone,
                    machine_type_for_c_isize(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                    p_12,
                    p_13,
                    p_14,
                    p_15,
                    p_16,
                    p_17,
                    p_18,
                    p_19,
                    p_20,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_2(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
        p_11: MachineType,
    ) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type_2(
                zone,
                machine_type_for_c_isize(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
                p_11,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_machine_type_2(
                    zone,
                    machine_type_for_c_isize(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                    p_11,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_3(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
        p_9: MachineType,
        p_10: MachineType,
    ) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type_3(
                zone,
                machine_type_for_c_isize(),
                p,
                p_2,
                p_3,
                p_4,
                p_5,
                p_6,
                p_7,
                p_8,
                p_9,
                p_10,
            ) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type_machine_type_3(
                    zone,
                    machine_type_for_c_isize(),
                    p,
                    p_2,
                    p_3,
                    p_4,
                    p_5,
                    p_6,
                    p_7,
                    p_8,
                    p_9,
                    p_10,
                ) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_4(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make_machine_type_machine_type(zone, machine_type_for_c_isize(), p, p_2, p_3)
                as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type(zone, machine_type_for_c_isize(), p, p_2, p_3)
                    as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_isize(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make_zone(zone, machine_type_for_c_isize(), p, p_2) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_zone(zone, machine_type_for_c_isize(), p, p_2) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_isize(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        CallHelper::<isize>::construct(
            this as *mut CallHelper<isize>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_isize(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<isize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c_isize(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<isize>::destroy(this as *mut CallHelper<isize>); }

    #[inline]
    pub unsafe fn generate_code_isize(this: *mut Self) { Self::generate(this); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<i16> {
    #[inline]
    pub unsafe fn construct_i16(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i16>::construct(
            this as *mut CallHelper<i16>,
            isolate,
            CSignature::make(zone, machine_type_for_c_i16()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i16>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i16()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<i16>::destroy(this as *mut CallHelper<i16>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<i8> {
    #[inline]
    pub unsafe fn construct_i8(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i8>::construct(
            this as *mut CallHelper<i8>,
            isolate,
            CSignature::make(zone, machine_type_for_c_i8()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<i8>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i8()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<i8>::destroy(this as *mut CallHelper<i8>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<u8> {
    #[inline]
    pub unsafe fn construct_u8(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<u8>::construct(
            this as *mut CallHelper<u8>,
            isolate,
            CSignature::make(zone, machine_type_for_c_u8()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<u8>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_u8()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<u8>::destroy(this as *mut CallHelper<u8>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn construct_u32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<u32>::construct(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::make(zone, machine_type_for_c_u32()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<u32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_u32()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<u32>::construct(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::make_machine_type_machine_type(zone, machine_type_for_c_u32(), p, p_2, p_3)
                as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<u32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type(zone, machine_type_for_c_u32(), p, p_2, p_3)
                    as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_u32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<u32>::construct(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_u32(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<u32>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c_u32(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<u32>::destroy(this as *mut CallHelper<u32>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn construct_usize(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<usize>::construct(
            this as *mut CallHelper<usize>,
            isolate,
            CSignature::make(zone, machine_type_for_c_usize()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<usize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_usize()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        CallHelper::<usize>::construct(
            this as *mut CallHelper<usize>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_usize(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<usize>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c_usize(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<usize>::destroy(this as *mut CallHelper<usize>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<u16> {
    #[inline]
    pub unsafe fn construct_u16(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<u16>::construct(
            this as *mut CallHelper<u16>,
            isolate,
            CSignature::make(zone, machine_type_for_c_u16()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<u16>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_u16()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<u16>::destroy(this as *mut CallHelper<u16>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<TaggedObject> {
    #[inline]
    pub unsafe fn construct_object(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<TaggedObject>::construct(
            this as *mut CallHelper<TaggedObject>,
            isolate,
            CSignature::make(zone, machine_type_for_c()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<TaggedObject>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_object(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        CallHelper::<TaggedObject>::construct(
            this as *mut CallHelper<TaggedObject>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<TaggedObject>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallHelper::<TaggedObject>::destroy(this as *mut CallHelper<TaggedObject>);
    }

    #[inline]
    pub unsafe fn check_number(this: *mut Self, expected: f64, number: TaggedObject) {
        check!(
            Object::same_value(
                FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(RawMachineAssembler::isolate(rt::base_after::<CallHelper<TaggedObject>, _, _>(
                        this
                    ))) as *mut FactoryBase<Factory>,
                    expected
                )
                .deref_2()
                .base,
                number
            ),
            c"Object::SameValue(*this->isolate()->factory()->NewNumber(expected), number)"
        );
    }

    #[inline]
    pub unsafe fn check_string(this: *mut Self, expected: *const i8, string: TaggedObject) {
        check!(
            Object::same_value(
                TaggedObject::from_tagged_impl(
                    Factory::internalize_utf8_string(
                        Isolate::factory(RawMachineAssembler::isolate(
                            rt::base_after::<CallHelper<TaggedObject>, _, _>(this)
                        )),
                        string_view::from_s(expected)
                    )
                    .deref()
                    .base
                    .base
                ),
                string
            ),
            c"Object::SameValue( *this->isolate()->factory()->InternalizeUtf8String(expected), string)"
        );
    }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<*mut rt::c_void> {
    #[inline]
    pub unsafe fn construct_void_ptr(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<*mut rt::c_void>::construct(
            this as *mut CallHelper<*mut rt::c_void>,
            isolate,
            CSignature::make(zone, machine_type_for_c_void()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<*mut rt::c_void>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_void()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_PTR_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallHelper::<*mut rt::c_void>::destroy(this as *mut CallHelper<*mut rt::c_void>);
    }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl RawMachineAssemblerTester<()> {
    #[inline]
    pub unsafe fn construct_void(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<()>::construct(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::make(zone, machine_type_for_c_void_void()) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<()>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_void_void()) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<()>::construct(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::make_machine_type_zone(zone, machine_type_for_c_void_void(), p, p_2, p_3, p_4)
                as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<()>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_zone(zone, machine_type_for_c_void_void(), p, p_2, p_3, p_4)
                    as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_machine_type_2(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<()>::construct(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::make_machine_type_machine_type(zone, machine_type_for_c_void_void(), p, p_2, p_3)
                as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<()>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type_machine_type(zone, machine_type_for_c_void_void(), p, p_2, p_3)
                    as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type_void(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<()>::construct(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::make_zone(zone, machine_type_for_c_void_void(), p, p_2) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<()>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_zone(zone, machine_type_for_c_void_void(), p, p_2) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_machine_type_void(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<()>::construct(
            this as *mut CallHelper<()>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_void_void(), p) as *mut MachineSignature,
        );
        RawMachineAssembler::construct(
            rt::base_after::<CallHelper<()>, _, _>(this),
            isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_machine_type(zone, machine_type_for_c_void_void(), p) as *const MachineSignature,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        (*this).base_call_helper.vptr = rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<()>::destroy(this as *mut CallHelper<()>); }

    pub unsafe fn generate_by_pointer(this: *mut Self) -> usize { Self::generate(this) }
}

impl<ReturnType: Copy> RawMachineAssemblerTester<ReturnType> {
    #[inline]
    pub unsafe fn generate_code(this: *mut Self) { Self::dyn_generate(this); }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        if (*this).code.base.is_null() {
            let schedule = RawMachineAssembler::export_for_test(rt::base_after::<CallHelper<ReturnType>, _, _>(this));
            rt::object!(
                info = OptimizedCompilationInfo::construct(
                    string_view::of(c"testing"),
                    (*this).zone,
                    (*this).kind,
                    builtin::NoBuiltinId
                )
            );
            (*this).code = Pipeline::generate_code_for_testing_with_call_descriptor(
                info,
                (*this).isolate,
                RawMachineAssembler::call_descriptor(rt::base_after::<CallHelper<ReturnType>, _, _>(this)),
                RawMachineAssembler::graph(rt::base_after::<CallHelper<ReturnType>, _, _>(this)),
                &AssemblerOptions::default((*this).isolate),
                schedule,
            );
        }
        Code::instruction_start((*this).code.to_handle_checked().arrow().arrow())
    }

    #[inline(always)]
    pub unsafe fn dyn_generate(this: *mut Self) -> usize {
        ((**(this as *const *const RawMachineAssemblerTesterVtable<ReturnType>)).generate)(this)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTesterVtable<ReturnType> {
    pub destroy: unsafe fn(*mut RawMachineAssemblerTester<ReturnType>),
    pub delete: unsafe fn(*mut RawMachineAssemblerTester<ReturnType>),
    pub generate: unsafe fn(*mut RawMachineAssemblerTester<ReturnType>) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for RawMachineAssemblerTester<bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<bool>) { RawMachineAssemblerTester::<bool>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_BOOL_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<bool> {
            destroy: RawMachineAssemblerTester::<bool>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<bool>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<bool>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<f64>) { RawMachineAssemblerTester::<f64>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<f64> {
            destroy: RawMachineAssemblerTester::<f64>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<f64>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<*mut i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<*mut i32>) {
        RawMachineAssemblerTester::<*mut i32>::destroy(this)
    }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_I32_PTR_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTesterVtable<*mut i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTesterVtable::<*mut i32> {
        destroy: RawMachineAssemblerTester::<*mut i32>::destroy,
        delete: |p0| unsafe {
            RawMachineAssemblerTester::<*mut i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: RawMachineAssemblerTester::<*mut i32>::generate_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for RawMachineAssemblerTester<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<i32>) { RawMachineAssemblerTester::<i32>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<i32> {
            destroy: RawMachineAssemblerTester::<i32>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<i32>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<isize>) { RawMachineAssemblerTester::<isize>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<isize> {
            destroy: RawMachineAssemblerTester::<isize>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<isize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<isize>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<i16>) { RawMachineAssemblerTester::<i16>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<i16> {
            destroy: RawMachineAssemblerTester::<i16>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<i16>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<i8>) { RawMachineAssemblerTester::<i8>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<i8> {
            destroy: RawMachineAssemblerTester::<i8>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<i8>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<u8>) { RawMachineAssemblerTester::<u8>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<u8> {
            destroy: RawMachineAssemblerTester::<u8>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<u8>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<u32>) { RawMachineAssemblerTester::<u32>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<u32> {
            destroy: RawMachineAssemblerTester::<u32>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<u32>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<usize>) { RawMachineAssemblerTester::<usize>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<usize> {
            destroy: RawMachineAssemblerTester::<usize>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<usize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<usize>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<u16>) { RawMachineAssemblerTester::<u16>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<u16> {
            destroy: RawMachineAssemblerTester::<u16>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<u16>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTester<TaggedObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<TaggedObject>) {
        RawMachineAssemblerTester::<TaggedObject>::destroy(this)
    }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTesterVtable<TaggedObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTesterVtable::<TaggedObject> {
        destroy: RawMachineAssemblerTester::<TaggedObject>::destroy,
        delete: |p0| unsafe {
            RawMachineAssemblerTester::<TaggedObject>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: RawMachineAssemblerTester::<TaggedObject>::generate_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for RawMachineAssemblerTester<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<*mut rt::c_void>) {
        RawMachineAssemblerTester::<*mut rt::c_void>::destroy(this)
    }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_VOID_PTR_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTesterVtable<*mut rt::c_void>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTesterVtable::<*mut rt::c_void> {
        destroy: RawMachineAssemblerTester::<*mut rt::c_void>::destroy,
        delete: |p0| unsafe {
            RawMachineAssemblerTester::<*mut rt::c_void>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: RawMachineAssemblerTester::<*mut rt::c_void>::generate_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for RawMachineAssemblerTester<()> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<()>) { RawMachineAssemblerTester::<()>::destroy(this) }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<()>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<()> {
            destroy: RawMachineAssemblerTester::<()>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTester::<()>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTester::<()>::generate_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester<ReturnType> {
    pub base: RawMachineAssemblerTester<i32>,
    pub test_graph_signature: *mut CSignature,
    pub parameter_nodes: [*mut Node; 4],
    pub return_parameter_index: u32,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_f64(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_f64(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
            p_4,
        );
        (*this).return_parameter_index = 4;
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 4>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_2(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
        );
        (*this).return_parameter_index = 3;
        let mut p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 3>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_3(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).test_graph_signature = CSignature::make_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
        );
        (*this).return_parameter_index = 2;
        let mut p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index = 1;
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    /// The BufferedRawMachineAssemblerTester adds a Store node to the IR graph
    /// to store the graph's return value in memory. The memory address for the
    /// Store node is provided as a parameter. By storing the return value in
    /// memory it is possible to return 64 bit values.
    #[inline]
    pub unsafe fn return_f64(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_f64().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_f64().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call_f64(this: *mut Self) -> f64 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }

    #[inline]
    pub unsafe fn call_f64_f64(this: *mut Self, mut p: f64, mut p_2: f64, mut p_3: f64) -> f64 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::verify_params_f64_f64_2((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_f32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_f32(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
            p_4,
        );
        (*this).return_parameter_index = 4;
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 4>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_3(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE);
        (*this).test_graph_signature = CSignature::make_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
        );
        (*this).return_parameter_index = 2;
        let mut p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index = 1;
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_f32(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_f32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_f32().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call_f32(this: *mut Self) -> f32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_i32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_2(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
        );
        (*this).return_parameter_index = 3;
        let mut p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 3>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_3(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).test_graph_signature = CSignature::make_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
        );
        (*this).return_parameter_index = 2;
        let mut p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index = 1;
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_i32(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_i32_i32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_i32_i32().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call_i32(this: *mut Self) -> i32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }

    #[inline]
    pub unsafe fn call_i32_i32(this: *mut Self, mut p: i32, mut p_2: i32, mut p_3: i32) -> i32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::verify_params_i32_i32_i32((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_i32_2(this: *mut Self, mut p: i32, mut p_2: i32) -> i32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        CSignature::verify_params_i32_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_5::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_isize(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_isize(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
            p_4,
        );
        (*this).return_parameter_index = 4;
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 4>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_2(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
        );
        (*this).return_parameter_index = 3;
        let mut p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 3>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_3(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
        );
        (*this).return_parameter_index = 2;
        let mut p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index = 1;
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_isize(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_isize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_isize().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call_isize(this: *mut Self) -> isize {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }

    #[inline]
    pub unsafe fn call_isize_isize(
        this: *mut Self,
        mut p: isize,
        mut p_2: isize,
        mut p_3: isize,
        mut p_4: isize,
    ) -> isize {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        CSignature::verify_params_isize_isize_2((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_void_ptr_ptr(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_i16(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_i16(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_i16().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_i16().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> i16 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i16 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i16>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_i8(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_i8(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_i8().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_i8().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> i8 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i8 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i8>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<u8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_u8(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_u8(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_u8().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_u8().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u8 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u8 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u8>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_u32(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_u32(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
            p_4,
        );
        (*this).return_parameter_index = 4;
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 4>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index = 1;
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_u32(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_u32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_u32().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call_u32(this: *mut Self) -> u32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_machine_type_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_zone(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
            p_2,
            p_3,
            p_4,
        );
        (*this).return_parameter_index = 4;
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 4>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
            p,
        );
        (*this).return_parameter_index = 1;
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_usize(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_usize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_usize().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }
}

impl BufferedRawMachineAssemblerTester<u16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_u16(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_u16(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_u16().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_u16().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u16 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u16 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u16>());
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<TaggedHeapObject> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_heap_object(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_HEAP_OBJECT_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }
}

impl BufferedRawMachineAssemblerTester<TaggedObject> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_object(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }
}

impl BufferedRawMachineAssemblerTester<TaggedSmi> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_smi(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_SMI_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }
}

impl BufferedRawMachineAssemblerTester<*mut rt::c_void> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<i32>::destroy(this as *mut RawMachineAssemblerTester<i32>);
    }

    #[inline]
    pub unsafe fn construct_void(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTester<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<i32>::zone(this as *mut RawMachineAssemblerTester<i32>),
            MachineType::Int32(),
        );
        (*this).return_parameter_index = 0;
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<i32>::generate(this as *mut RawMachineAssemblerTester<i32>)
    }

    #[inline]
    pub unsafe fn return_void(this: *mut Self, input: *mut Node) {
        if machine_type_for_c_void().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c_void().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut rt::c_void {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = std::ptr::null_mut::<rt::c_void>();
        mem_copy(
            &raw mut return_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<*mut rt::c_void>(),
        );
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl<ReturnType: Copy> BufferedRawMachineAssemblerTester<ReturnType> {
    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn parameter(this: *mut Self, index: usize) -> *mut Node {
        check_gt_2!(arraysize!((*this).parameter_nodes), index, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(index)
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, input: *mut Node) {
        if machine_type_for_c().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                MachineType::PointerRepresentation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            RawMachineAssembler::store(
                &raw mut (*this).base.base_raw_machine_assembler,
                machine_type_for_c().representation(),
                RawMachineAssembler::parameter(
                    &raw mut (*this).base.base_raw_machine_assembler,
                    (*this).return_parameter_index as usize,
                ),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(
            &raw mut (*this).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*this).base.base_raw_machine_assembler, 1234),
        );
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self) -> ReturnType
    where
        ReturnType: New,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = <ReturnType as New>::new();
        mem_copy(
            &raw mut return_value as *mut rt::c_void,
            &raw mut zap_data as *const rt::c_void,
            size_of::<ReturnType>(),
        );
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_i32(this as *mut CallHelper<i32>, &raw mut return_value as *mut rt::c_void);
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn call_3<Params0: Copy, Params1: Copy>(this: *mut Self, mut p: Params0, mut p_2: Params1) -> f64
    where
        CSignature: call_tester::VerifyParams_3<Params0, Params1>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        <CSignature as call_tester::VerifyParams_3<Params0, Params1>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_5::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call<Params0: Copy>(this: *mut Self, mut p: Params0) -> f64
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_f64_2<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: f64,
        mut p_4: f64,
    ) -> f64
    where
        CSignature: VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        <CSignature as VerifyParams<Params0>>::verify_params((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_void_ptr_ptr(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(this: *mut Self, mut p: Params0) -> f32
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_3<Params0: Copy>(this: *mut Self, mut p: Params0, mut p_2: Params0) -> f32
    where
        CSignature: VerifyParams_6<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        <CSignature as VerifyParams_6<Params0>>::verify_params((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_5::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_f32_2<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: f32,
        mut p_4: f32,
    ) -> f32
    where
        CSignature: VerifyParams_2<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        <CSignature as VerifyParams_2<Params0>>::verify_params((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_void_ptr_ptr(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(this: *mut Self, mut p: Params0) -> i32
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<i32>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(this: *mut Self, mut p: Params0) -> isize
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_isize_2<Params1: Copy>(this: *mut Self, mut p: isize, mut p_2: Params1) -> isize
    where
        CSignature: call_tester::VerifyParams_3<isize, Params1>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        <CSignature as call_tester::VerifyParams_3<isize, Params1>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_5::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_3<Params2: Copy>(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: Params2) -> isize
    where
        CSignature: VerifyParams_4<Params2>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<isize>());
        <CSignature as VerifyParams_4<Params2>>::verify_params((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_8::<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(this: *mut Self, mut p: Params0) -> u32
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_i32<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: i32,
        mut p_4: i32,
    ) -> u32
    where
        CSignature: VerifyParams_3<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        <CSignature as VerifyParams_3<Params0>>::verify_params((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<i32>::call_void_ptr_void_ptr_ptr(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(this: *mut Self, mut p: Params0) -> usize
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: usize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_6::<*mut rt::c_void>(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_usize<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: usize,
        mut p_4: usize,
    ) -> usize
    where
        CSignature: call_tester::VerifyParams_2<Params0, usize, usize>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: usize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        <CSignature as call_tester::VerifyParams_2<Params0, usize, usize>>::verify_params(
            (*this).test_graph_signature as *mut MachineSignature,
        );
        CallHelper::<i32>::call_void_ptr_void_ptr_ptr(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTesterVtable<ReturnType> {
    pub destroy: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>),
    pub delete: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>),
    pub generate: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<f64>) {
        BufferedRawMachineAssemblerTester::<f64>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<f64> {
        destroy: BufferedRawMachineAssemblerTester::<f64>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<f64>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<f32>) {
        BufferedRawMachineAssemblerTester::<f32>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<f32> {
        destroy: BufferedRawMachineAssemblerTester::<f32>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<f32>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<i32>) {
        BufferedRawMachineAssemblerTester::<i32>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<i32> {
        destroy: BufferedRawMachineAssemblerTester::<i32>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<i32>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<isize>) {
        BufferedRawMachineAssemblerTester::<isize>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<isize> {
        destroy: BufferedRawMachineAssemblerTester::<isize>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<isize>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<i16>) {
        BufferedRawMachineAssemblerTester::<i16>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<i16> {
        destroy: BufferedRawMachineAssemblerTester::<i16>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<i16>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<i8>) {
        BufferedRawMachineAssemblerTester::<i8>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<i8> {
        destroy: BufferedRawMachineAssemblerTester::<i8>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<i8>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u8>) {
        BufferedRawMachineAssemblerTester::<u8>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<u8> {
        destroy: BufferedRawMachineAssemblerTester::<u8>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<u8>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u32>) {
        BufferedRawMachineAssemblerTester::<u32>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<u32> {
        destroy: BufferedRawMachineAssemblerTester::<u32>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<u32>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<usize>) {
        BufferedRawMachineAssemblerTester::<usize>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<usize> {
        destroy: BufferedRawMachineAssemblerTester::<usize>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<usize>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u16>) {
        BufferedRawMachineAssemblerTester::<u16>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<u16> {
        destroy: BufferedRawMachineAssemblerTester::<u16>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<u16>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<TaggedHeapObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<TaggedHeapObject>) {
        BufferedRawMachineAssemblerTester::<TaggedHeapObject>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_HEAP_OBJECT_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<TaggedHeapObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<TaggedHeapObject> {
        destroy: BufferedRawMachineAssemblerTester::<TaggedHeapObject>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<TaggedHeapObject>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<TaggedHeapObject>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<TaggedObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<TaggedObject>) {
        BufferedRawMachineAssemblerTester::<TaggedObject>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<TaggedObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<TaggedObject> {
        destroy: BufferedRawMachineAssemblerTester::<TaggedObject>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<TaggedObject>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<TaggedObject>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<TaggedSmi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<TaggedSmi>) {
        BufferedRawMachineAssemblerTester::<TaggedSmi>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_SMI_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<TaggedSmi>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<TaggedSmi> {
        destroy: BufferedRawMachineAssemblerTester::<TaggedSmi>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<TaggedSmi>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<TaggedSmi>::generate,
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for BufferedRawMachineAssemblerTester<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<*mut rt::c_void>) {
        BufferedRawMachineAssemblerTester::<*mut rt::c_void>::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<*mut rt::c_void>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<*mut rt::c_void> {
        destroy: BufferedRawMachineAssemblerTester::<*mut rt::c_void>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<*mut rt::c_void>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<*mut rt::c_void>::generate,
        _of: std::marker::PhantomData,
    },
},));

rt::forward!(BufferedRawMachineAssemblerTester<f64> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<f64>::construct_f64);
rt::forward!(BufferedRawMachineAssemblerTester<f64> as run_native_calls_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) = BufferedRawMachineAssemblerTester::<f64>::construct_machine_type_machine_type);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<f32>::construct_f32);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as run_native_calls_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) = BufferedRawMachineAssemblerTester::<f32>::construct_machine_type_machine_type);
rt::forward!(BufferedRawMachineAssemblerTester<i32> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<i32>::construct_i32);
rt::forward!(BufferedRawMachineAssemblerTester<i32> as run_native_calls_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) = BufferedRawMachineAssemblerTester::<i32>::construct_machine_type_machine_type);
rt::forward!(BufferedRawMachineAssemblerTester<isize> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<isize>::construct_isize);
rt::forward!(BufferedRawMachineAssemblerTester<isize> as run_native_calls_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) = BufferedRawMachineAssemblerTester::<isize>::construct_machine_type_machine_type);
rt::forward!(BufferedRawMachineAssemblerTester<i16> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<i16>::construct_i16);
rt::forward!(BufferedRawMachineAssemblerTester<i8> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<i8>::construct_i8);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<u32>::construct_u32);
rt::forward!(BufferedRawMachineAssemblerTester<u16> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<u16>::construct_u16);
rt::forward!(BufferedRawMachineAssemblerTester<TaggedHeapObject> as atomic_load_store_codegen_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<TaggedHeapObject>::construct_heap_object);
rt::forward!(BufferedRawMachineAssemblerTester<TaggedObject> as atomic_load_store_codegen_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<TaggedObject>::construct_object);
rt::forward!(BufferedRawMachineAssemblerTester<TaggedSmi> as atomic_load_store_codegen_unittest::Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<TaggedSmi>::construct_smi);
rt::forward!(BufferedRawMachineAssemblerTester<*mut rt::c_void> as Construct: construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) = BufferedRawMachineAssemblerTester::<*mut rt::c_void>::construct_void);
rt::forward!(BufferedRawMachineAssemblerTester<f64> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<f64>::return_f64);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<f32>::return_f32);
rt::forward!(BufferedRawMachineAssemblerTester<i32> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<i32>::return_i32);
rt::forward!(BufferedRawMachineAssemblerTester<isize> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<isize>::return_isize);
rt::forward!(BufferedRawMachineAssemblerTester<i16> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<i16>::return_i16);
rt::forward!(BufferedRawMachineAssemblerTester<i8> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<i8>::return_i8);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<u32>::return_u32);
rt::forward!(BufferedRawMachineAssemblerTester<usize> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<usize>::return_usize);
rt::forward!(BufferedRawMachineAssemblerTester<u16> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<u16>::return_u16);
rt::forward!(BufferedRawMachineAssemblerTester<*mut rt::c_void> as Return: return_(this: *mut Self, input: *mut Node) = BufferedRawMachineAssemblerTester::<*mut rt::c_void>::return_void);

pub trait VerifyParams_4<Params2>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams<Params0>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_2<Params0>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_3<Params0>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

rt::forward!(BufferedRawMachineAssemblerTester<f64> as Call<f64>: call(this: *mut Self) -> f64 = BufferedRawMachineAssemblerTester::<f64>::call_f64);

impl<Params0: Copy> run_native_calls_unittest::Call<Params0, f64> for BufferedRawMachineAssemblerTester<f64>
where
    CSignature: call_tester::VerifyParams<Params0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: Params0) -> f64 {
        BufferedRawMachineAssemblerTester::<f64>::call::<Params0>(this, p)
    }
}

rt::forward!(BufferedRawMachineAssemblerTester<f32> as Call<f32>: call(this: *mut Self) -> f32 = BufferedRawMachineAssemblerTester::<f32>::call_f32);

impl<Params0: Copy> run_native_calls_unittest::Call<Params0, f32> for BufferedRawMachineAssemblerTester<f32>
where
    CSignature: call_tester::VerifyParams<Params0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: Params0) -> f32 {
        BufferedRawMachineAssemblerTester::<f32>::call::<Params0>(this, p)
    }
}

rt::forward!(BufferedRawMachineAssemblerTester<i32> as Call<i32>: call(this: *mut Self) -> i32 = BufferedRawMachineAssemblerTester::<i32>::call_i32);

impl<Params0: Copy> run_native_calls_unittest::Call<Params0, i32> for BufferedRawMachineAssemblerTester<i32>
where
    CSignature: call_tester::VerifyParams<Params0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: Params0) -> i32 {
        BufferedRawMachineAssemblerTester::<i32>::call::<Params0>(this, p)
    }
}

rt::forward!(BufferedRawMachineAssemblerTester<isize> as Call<isize>: call(this: *mut Self) -> isize = BufferedRawMachineAssemblerTester::<isize>::call_isize);

impl<Params0: Copy> run_native_calls_unittest::Call<Params0, isize> for BufferedRawMachineAssemblerTester<isize>
where
    CSignature: call_tester::VerifyParams<Params0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, p: Params0) -> isize {
        BufferedRawMachineAssemblerTester::<isize>::call::<Params0>(this, p)
    }
}

rt::forward!(BufferedRawMachineAssemblerTester<i16> as Call<i16>: call(this: *mut Self) -> i16 = BufferedRawMachineAssemblerTester::<i16>::call);
rt::forward!(BufferedRawMachineAssemblerTester<i8> as Call<i8>: call(this: *mut Self) -> i8 = BufferedRawMachineAssemblerTester::<i8>::call);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Call<u32>: call(this: *mut Self) -> u32 = BufferedRawMachineAssemblerTester::<u32>::call_u32);
rt::forward!(BufferedRawMachineAssemblerTester<u16> as Call<u16>: call(this: *mut Self) -> u16 = BufferedRawMachineAssemblerTester::<u16>::call);
rt::forward!(BufferedRawMachineAssemblerTester<*mut rt::c_void> as Call<*mut rt::c_void>: call(this: *mut Self) -> *mut rt::c_void = BufferedRawMachineAssemblerTester::<*mut rt::c_void>::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTesterVoid {
    pub base: RawMachineAssemblerTester<()>,
    pub test_graph_signature: *mut CSignature,
    pub parameter_nodes: [*mut Node; 4],
}

impl BufferedRawMachineAssemblerTesterVoid {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTester::<()>::destroy(this as *mut RawMachineAssemblerTester<()>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester::<()>::construct_void(this as *mut RawMachineAssemblerTester<()>, isolate, zone);
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE);
        (*this).test_graph_signature = CSignature::make(
            RawMachineAssemblerTester::<()>::zone(this as *mut RawMachineAssemblerTester<()>),
            MachineType::None_(),
        );
        let mut p_arr =
            array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array_0::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<()>::construct_machine_type_machine_type_machine_type(
            this as *mut RawMachineAssemblerTester<()>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_zone(
            RawMachineAssemblerTester::<()>::zone(this as *mut RawMachineAssemblerTester<()>),
            MachineType::None_(),
            p,
            p_2,
            p_3,
            p_4,
        );
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 4>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_void(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<()>::construct_machine_type_machine_type_machine_type_2(
            this as *mut RawMachineAssemblerTester<()>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type_machine_type(
            RawMachineAssemblerTester::<()>::zone(this as *mut RawMachineAssemblerTester<()>),
            MachineType::None_(),
            p,
            p_2,
            p_3,
        );
        let mut p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 3>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<()>::construct_machine_type_machine_type_void(
            this as *mut RawMachineAssemblerTester<()>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE);
        (*this).test_graph_signature = CSignature::make_zone(
            RawMachineAssemblerTester::<()>::zone(this as *mut RawMachineAssemblerTester<()>),
            MachineType::None_(),
            p,
            p_2,
        );
        let mut p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 2>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_zone(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        RawMachineAssemblerTester::<()>::construct_machine_type_void(
            this as *mut RawMachineAssemblerTester<()>,
            isolate,
            zone,
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr = rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE);
        (*this).test_graph_signature = CSignature::make_machine_type(
            RawMachineAssemblerTester::<()>::zone(this as *mut RawMachineAssemblerTester<()>),
            MachineType::None_(),
            p,
        );
        let mut p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(i) = RawMachineAssembler::load(
                &raw mut (*this).base.base_raw_machine_assembler,
                *array::<MachineType, 1>::index_mut(&raw mut p_arr, i),
                RawMachineAssembler::parameter(&raw mut (*this).base.base_raw_machine_assembler, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTester::<()>::generate(this as *mut RawMachineAssemblerTester<()>)
    }

    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn parameter(this: *mut Self, index: usize) -> *mut Node {
        check_gt_2!(arraysize!((*this).parameter_nodes), index, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *(&raw mut (*this).parameter_nodes as *mut *mut Node).add(index)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        CSignature::verify_params_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<()>::call_void(this as *mut CallHelper<()>);
    }

    #[inline]
    pub unsafe fn call_f64(this: *mut Self, mut p: f64) {
        CSignature::verify_params_f64_machine_signature((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<()>::call_void_ptr_void(this as *mut CallHelper<()>, &raw mut p as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn call_isize_isize(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: isize, mut p_4: isize) {
        CSignature::verify_params_isize_isize_2((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<()>::call_void_ptr_void_ptr_ptr(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn call_isize_void(this: *mut Self, mut p: isize, mut p_2: isize, mut p_3: isize) {
        CSignature::verify_params_isize_isize_3((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<()>::call_void_ptr_void_ptr(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn call_void(this: *mut Self, mut p: isize, mut p_2: isize) {
        CSignature::verify_params_isize_machine_signature_isize((*this).test_graph_signature as *mut MachineSignature);
        CallHelper::<()>::call_void_2(
            this as *mut CallHelper<()>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTesterVoidVtable {
    pub destroy: unsafe fn(*mut BufferedRawMachineAssemblerTesterVoid),
    pub delete: unsafe fn(*mut BufferedRawMachineAssemblerTesterVoid),
    pub generate: unsafe fn(*mut BufferedRawMachineAssemblerTesterVoid) -> usize,
}

impl rt::Destroy for BufferedRawMachineAssemblerTesterVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTesterVoid) {
        BufferedRawMachineAssemblerTesterVoid::destroy(this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVoidVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVoidVtable {
        destroy: BufferedRawMachineAssemblerTesterVoid::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTesterVoid::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTesterVoid::generate,
    },
},));

pub const CHECK_VALUE: i32 = -1715540530;

/// TODO(titzer): use the C-style calling convention, or any register-based
/// calling convention for binop tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopTester<CType, const USE_RESULT_BUFFER: bool> {
    pub t: *mut RawMachineAssemblerTester<i32>,
    pub param0: *mut Node,
    pub param1: *mut Node,
    pub type_: MachineType,
    pub p0: CType,
    pub p1: CType,
    pub result: CType,
}

impl BinopTester<f64, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>, type_: MachineType) {
        (*this).t = tester;
        (*this).param0 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0.0;
        (*this).p1 = 0.0;
        (*this).result = 0.0;
    }
}

impl BinopTester<f32, true> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>, type_: MachineType) {
        (*this).t = tester;
        (*this).param0 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0.0;
        (*this).p1 = 0.0;
        (*this).result = 0.0;
    }
}

impl BinopTester<i32, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>, type_: MachineType) {
        (*this).t = tester;
        (*this).param0 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0;
        (*this).p1 = 0;
        (*this).result = 0;
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, a0: i32, a1: i32) -> i32 {
        (*this).p0 = a0;
        (*this).p1 = a1;
        CallHelper::<i32>::call((*this).t as *mut CallHelper<i32>)
    }
}

impl BinopTester<isize, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>, type_: MachineType) {
        (*this).t = tester;
        (*this).param0 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0;
        (*this).p1 = 0;
        (*this).result = 0;
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, a0: isize, a1: isize) -> isize {
        (*this).p0 = a0;
        (*this).p1 = a1;
        CallHelper::<i32>::call((*this).t as *mut CallHelper<i32>) as isize
    }
}

impl BinopTester<u32, false> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>, type_: MachineType) {
        (*this).t = tester;
        (*this).param0 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p0 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).param1 = RawMachineAssembler::load_from_pointer(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            &raw mut (*this).p1 as *mut rt::c_void,
            type_,
            0,
        );
        (*this).type_ = type_;
        (*this).p0 = 0;
        (*this).p1 = 0;
        (*this).result = 0;
    }
}

impl<CType: Copy> BinopTester<CType, true> {
    #[inline]
    pub unsafe fn call(this: *mut Self, a0: CType, a1: CType) -> CType {
        (*this).p0 = a0;
        (*this).p1 = a1;
        let _cmp = cmp_eq_impl_i32(CHECK_VALUE, CallHelper::<i32>::call((*this).t as *mut CallHelper<i32>));
        rt::check!(_cmp, v8_fatal, c"CHECK_VALUE == T->Call()");
        (*this).result
    }

    #[inline]
    pub unsafe fn add_return(this: *mut Self, val: *mut Node) {
        RawMachineAssembler::store_node(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            (*this).type_.representation(),
            RawMachineAssembler::pointer_constant(
                rt::base_after::<CallHelper<i32>, _, _>((*this).t),
                &raw mut (*this).result as *mut rt::c_void,
            ),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>((*this).t), 0),
            val,
            WriteBarrierKind::NoWriteBarrier,
        );
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>((*this).t),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>((*this).t), CHECK_VALUE),
        );
    }
}

impl<CType: Copy> BinopTester<CType, false> {
    #[inline]
    pub unsafe fn add_return(this: *mut Self, val: *mut Node) {
        RawMachineAssembler::return_(rt::base_after::<CallHelper<i32>, _, _>((*this).t), val);
    }
}

/// A helper class for testing code sequences that take two int parameters and
/// return an int value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopTester {
    pub base: BinopTester<i32, false>,
}

impl Int32BinopTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>) {
        BinopTester::<i32, false>::construct(this as *mut BinopTester<i32, false>, tester, MachineType::Int32());
    }
}

/// A helper class for testing code sequences that take two int parameters and
/// return an int value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64BinopTester {
    pub base: BinopTester<isize, false>,
}

impl Int64BinopTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>) {
        BinopTester::<isize, false>::construct(this as *mut BinopTester<isize, false>, tester, MachineType::Int64());
    }
}

/// A helper class for testing code sequences that take two uint parameters and
/// return an uint value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32BinopTester {
    pub base: BinopTester<u32, false>,
}

impl Uint32BinopTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>) {
        BinopTester::<u32, false>::construct(this as *mut BinopTester<u32, false>, tester, MachineType::Uint32());
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, a0: u32, a1: u32) -> u32 {
        (*this).base.p0 = a0;
        (*this).base.p1 = a1;
        CallHelper::<i32>::call((*this).base.t as *mut CallHelper<i32>) as u32
    }
}

/// A helper class for testing code sequences that take two float parameters and
/// return a float value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32BinopTester {
    pub base: BinopTester<f32, true>,
}

impl Float32BinopTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>) {
        BinopTester::<f32, true>::construct(this as *mut BinopTester<f32, true>, tester, MachineType::Float32());
    }
}

/// A helper class for testing code sequences that take two double parameters and
/// return a double value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64BinopTester {
    pub base: BinopTester<f64, true>,
}

impl Float64BinopTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tester: *mut RawMachineAssemblerTester<i32>) {
        BinopTester::<f64, true>::construct(this as *mut BinopTester<f64, true>, tester, MachineType::Float64());
    }
}

/// A helper class for integer binary operations. Wraps a machine opcode and
/// provides evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntBinopWrapper<T> {
    pub opcode: IrOpcodeValue,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> IntBinopWrapper<T> {
    #[inline]
    pub unsafe fn new(op: IrOpcodeValue) -> Self { Self { opcode: op, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op(self, machine: *mut MachineOperatorBuilder) -> *const Operator {
        match self.opcode {
            IrOpcodeValue::Int32Add => MachineOperatorBuilder::int32_add(machine),
            IrOpcodeValue::Int32Sub => MachineOperatorBuilder::int32_sub(machine),
            IrOpcodeValue::Int32Mul => MachineOperatorBuilder::int32_mul(machine),
            IrOpcodeValue::Word32And => MachineOperatorBuilder::word32_and(machine),
            IrOpcodeValue::Word32Or => MachineOperatorBuilder::word32_or(machine),
            IrOpcodeValue::Word32Xor => MachineOperatorBuilder::word32_xor(machine),
            IrOpcodeValue::Int64Add => MachineOperatorBuilder::int64_add(machine),
            IrOpcodeValue::Int64Sub => MachineOperatorBuilder::int64_sub(machine),
            IrOpcodeValue::Int64Mul => MachineOperatorBuilder::int64_mul(machine),
            IrOpcodeValue::Word64And => MachineOperatorBuilder::word64_and(machine),
            IrOpcodeValue::Word64Or => MachineOperatorBuilder::word64_or(machine),
            IrOpcodeValue::Word64Xor => MachineOperatorBuilder::word64_xor(machine),
            _ => unreachable!(),
        }
    }
}

impl IntBinopWrapper<u32> {
    #[inline]
    pub unsafe fn eval(self, a: u32, b: u32) -> u32 {
        match self.opcode {
            IrOpcodeValue::Int32Add | IrOpcodeValue::Int64Add => a.wrapping_add(b),
            IrOpcodeValue::Int32Sub | IrOpcodeValue::Int64Sub => a.wrapping_sub(b),
            IrOpcodeValue::Int32Mul | IrOpcodeValue::Int64Mul => a.wrapping_mul(b),
            IrOpcodeValue::Word32And | IrOpcodeValue::Word64And => a & b,
            IrOpcodeValue::Word32Or | IrOpcodeValue::Word64Or => a | b,
            IrOpcodeValue::Word32Xor | IrOpcodeValue::Word64Xor => a ^ b,
            _ => unreachable!(),
        }
    }
}

impl IntBinopWrapper<usize> {
    #[inline]
    pub unsafe fn eval(self, a: usize, b: usize) -> usize {
        match self.opcode {
            IrOpcodeValue::Int32Add | IrOpcodeValue::Int64Add => a.wrapping_add(b),
            IrOpcodeValue::Int32Sub | IrOpcodeValue::Int64Sub => a.wrapping_sub(b),
            IrOpcodeValue::Int32Mul | IrOpcodeValue::Int64Mul => a.wrapping_mul(b),
            IrOpcodeValue::Word32And | IrOpcodeValue::Word64And => a & b,
            IrOpcodeValue::Word32Or | IrOpcodeValue::Word64Or => a | b,
            IrOpcodeValue::Word32Xor | IrOpcodeValue::Word64Xor => a ^ b,
            _ => unreachable!(),
        }
    }
}

/// A helper class for testing compares. Wraps a machine opcode and provides
/// evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareWrapper {
    pub opcode: IrOpcodeValue,
}

impl CompareWrapper {
    #[inline]
    pub unsafe fn new(op: IrOpcodeValue) -> Self { Self { opcode: op } }

    #[inline]
    pub unsafe fn make_node(self, m: *mut RawMachineAssemblerTester<i32>, a: *mut Node, b: *mut Node) -> *mut Node {
        RawMachineAssembler::add_node_with_n1_node(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            self.op(RawMachineAssembler::machine(rt::base_after::<CallHelper<i32>, _, _>(m))),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn op(self, machine: *mut MachineOperatorBuilder) -> *const Operator {
        match self.opcode {
            IrOpcodeValue::Word32Equal => MachineOperatorBuilder::word32_equal(machine),
            IrOpcodeValue::Int32LessThan => MachineOperatorBuilder::int32_less_than(machine),
            IrOpcodeValue::Int32LessThanOrEqual => MachineOperatorBuilder::int32_less_than_or_equal(machine),
            IrOpcodeValue::Uint32LessThan => MachineOperatorBuilder::uint32_less_than(machine),
            IrOpcodeValue::Uint32LessThanOrEqual => MachineOperatorBuilder::uint32_less_than_or_equal(machine),
            IrOpcodeValue::Word64Equal => MachineOperatorBuilder::word64_equal(machine),
            IrOpcodeValue::Int64LessThan => MachineOperatorBuilder::int64_less_than(machine),
            IrOpcodeValue::Int64LessThanOrEqual => MachineOperatorBuilder::int64_less_than_or_equal(machine),
            IrOpcodeValue::Uint64LessThan => MachineOperatorBuilder::uint64_less_than(machine),
            IrOpcodeValue::Uint64LessThanOrEqual => MachineOperatorBuilder::uint64_less_than_or_equal(machine),
            IrOpcodeValue::Float64Equal => MachineOperatorBuilder::float64_equal(machine),
            IrOpcodeValue::Float64LessThan => MachineOperatorBuilder::float64_less_than(machine),
            IrOpcodeValue::Float64LessThanOrEqual => MachineOperatorBuilder::float64_less_than_or_equal(machine),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn int32_compare(self, a: i32, b: i32) -> bool {
        match self.opcode {
            IrOpcodeValue::Word32Equal => a == b,
            IrOpcodeValue::Int32LessThan => a < b,
            IrOpcodeValue::Int32LessThanOrEqual => a <= b,
            IrOpcodeValue::Uint32LessThan => (a as u32) < b as u32,
            IrOpcodeValue::Uint32LessThanOrEqual => a as u32 <= b as u32,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn int64_compare(self, a: isize, b: isize) -> bool {
        match self.opcode {
            IrOpcodeValue::Word64Equal => a == b,
            IrOpcodeValue::Int64LessThan => a < b,
            IrOpcodeValue::Int64LessThanOrEqual => a <= b,
            IrOpcodeValue::Uint64LessThan => (a as usize) < b as usize,
            IrOpcodeValue::Uint64LessThanOrEqual => a as usize <= b as usize,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn float64_compare(self, a: f64, b: f64) -> bool {
        match self.opcode {
            IrOpcodeValue::Float64Equal => a == b,
            IrOpcodeValue::Float64LessThan => a < b,
            IrOpcodeValue::Float64LessThanOrEqual => a <= b,
            _ => unreachable!(),
        }
    }
}

/// A small closure class to generate code for a function of two inputs that
/// produces a single output so that it can be used in many different contexts.
/// The {expected()} method should compute the expected output for a given
/// pair of inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGen {
    pub vptr: *const rt::Table,
}

impl BinopGen {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BINOP_GEN_VTABLE) } }

    #[inline(always)]
    pub unsafe fn gen_(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>, a: *mut Node, b: *mut Node) {
        ((**(this as *const *const BinopGenVtable)).gen_)(this, m, a, b)
    }

    #[inline(always)]
    pub unsafe fn expected(this: *mut Self, a: i32, b: i32) -> i32 {
        ((**(this as *const *const BinopGenVtable)).expected)(this, a, b)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGenVtable {
    pub gen_: unsafe fn(*mut BinopGen, *mut RawMachineAssemblerTester<i32>, *mut Node, *mut Node),
    pub expected: unsafe fn(*mut BinopGen, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut BinopGen),
    pub delete: unsafe fn(*mut BinopGen),
}

pub static BINOP_GEN_VTABLE: rt::Const<(rt::VTable<BinopGenVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinopGenVtable {
        gen_: |p0, p1, p2, p3| rt::pure_virtual(),
        expected: |p0, p1, p2| rt::pure_virtual(),
        destroy: BinopGen::destroy,
        delete: |p0| unsafe {
            BinopGen::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// A helper class to generate various combination of input shape combinations
/// and run the generated code to ensure it produces the correct results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopInputShapeTester {
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub gen_: *mut BinopGen,
    pub input_a: i32,
    pub input_b: i32,
}

impl Int32BinopInputShapeTester {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, zone: *mut Zone, g: *mut BinopGen) -> Self {
        Self { isolate, zone, gen_: g, input_a: 0, input_b: 0 }
    }
}

/// Mostly same as CHECK_EQ() but customized for compressed tagged values.
#[inline]
pub unsafe fn check_eq<CType: Copy>(in_value: CType, out_value: CType)
where
    CType: CmpEqImpl<CType>,
{
    let _cmp = <CType as CmpEqImpl<CType>>::cmp_eq_impl(in_value, out_value);
    rt::check!(_cmp, v8_fatal, c"in_value == out_value");
}

/// Specializations for checking the result of compressing store.
#[inline]
pub unsafe fn check_eq_object(in_value: TaggedObject, out_value: TaggedObject) {
    // Compare only lower 32-bits of the value because tagged load/stores are
    // 32-bit operations anyway.
    check_eq_2!(
        in_value.base.ptr() as u32,
        out_value.base.ptr() as u32,
        c"static_cast<Tagged_t>(in_value.ptr()) == static_cast<Tagged_t>(out_value.ptr())"
    );
}

rt::forward!(TaggedObject as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_object);

#[inline]
pub unsafe fn check_eq_heap_object(in_value: TaggedHeapObject, out_value: TaggedHeapObject) {
    check_eq_object(TaggedObject::from_tagged_impl(in_value.base), TaggedObject::from_tagged_impl(out_value.base));
}

rt::forward!(TaggedHeapObject as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_heap_object);

#[inline]
pub unsafe fn check_eq_smi(in_value: TaggedSmi, out_value: TaggedSmi) {
    check_eq_object(TaggedObject::from_tagged_impl(in_value.base), TaggedObject::from_tagged_impl(out_value.base));
}

rt::forward!(TaggedSmi as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_smi);

impl Int32BinopInputShapeTester {
    pub unsafe fn test_all_input_shapes(this: *mut Self) {
        let inputs = ValueHelper::int32_vector();
        let mut num_int_inputs = inputs.size() as i32;
        if num_int_inputs > 16 {
            num_int_inputs = 16; // limit to 16 inputs
        }
        for i in -2..num_int_inputs {
            // for all left shapes
            for j in -2..num_int_inputs {
                // for all right shapes
                if i >= 0 && j >= 0 {
                    // No constant/constant combos
                    break;
                }
                rt::object!(
                    m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                        (*this).isolate,
                        (*this).zone,
                        MachineType::Int32(),
                        MachineType::Int32()
                    )
                );
                let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
                let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
                // left = Parameter | Load | Constant
                let n0: *mut Node = if i == -2 {
                    p0
                } else if i == -1 {
                    RawMachineAssembler::load_from_pointer(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        &raw mut (*this).input_a as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    RawMachineAssembler::int32_constant(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        *inputs.index(i as usize),
                    )
                };
                // right = Parameter | Load | Constant
                let n1: *mut Node = if j == -2 {
                    p1
                } else if j == -1 {
                    RawMachineAssembler::load_from_pointer(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        &raw mut (*this).input_b as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    RawMachineAssembler::int32_constant(
                        rt::base_after::<CallHelper<i32>, _, _>(m),
                        *inputs.index(j as usize),
                    )
                };
                BinopGen::gen_((*this).gen_, m, n0, n1);
                if i >= 0 {
                    (*this).input_a = *inputs.index(i as usize);
                    Self::run_right(this, m);
                } else if j >= 0 {
                    (*this).input_b = *inputs.index(j as usize);
                    Self::run_left(this, m);
                } else {
                    Self::run(this, m);
                }
            }
        }
    }

    pub unsafe fn run(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>) {
        let range = ValueHelper::int32_vector();
        for pl in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for pr in rt::values(range_2.begin(), range_2.end()) {
                (*this).input_a = pl;
                (*this).input_b = pr;
                let expect = BinopGen::expected((*this).gen_, (*this).input_a, (*this).input_b);
                logging::check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                    c"expect == m->Call(input_a, input_b)"
                );
            }
        }
    }

    pub unsafe fn run_left(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>) {
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            (*this).input_a = i as i32;
            let expect = BinopGen::expected((*this).gen_, (*this).input_a, (*this).input_b);
            logging::check_eq!(
                expect,
                CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                c"expect == m->Call(input_a, input_b)"
            );
        }
    }

    pub unsafe fn run_right(this: *mut Self, m: *mut RawMachineAssemblerTester<i32>) {
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            (*this).input_b = i as i32;
            let expect = BinopGen::expected((*this).gen_, (*this).input_a, (*this).input_b);
            logging::check_eq!(
                expect,
                CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                c"expect == m->Call(input_a, input_b)"
            );
        }
    }
}
