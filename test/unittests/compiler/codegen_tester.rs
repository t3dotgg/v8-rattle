// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/codegen-tester.cc, test/unittests/compiler/codegen-tester.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::New;
use crate::lib::array::{array, array_0};
use crate::lib::string_view::string_view;
use crate::lib::utility::__empty;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_gt, unreachable, v8_fatal};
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
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeHandle;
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
use crate::test_::unittests::compiler::atomic_load_store_codegen_unittest;
use crate::test_::unittests::compiler::run_load_store_unittest::{Call, CheckEq, Construct, Return};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester<ReturnType> {
    pub base_call_helper: CallHelper<ReturnType>,
    pub base_raw_machine_assembler: RawMachineAssembler,
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub kind: CodeKind,
    pub code: MaybeHandle<Code>,
    pub _of: PhantomData<ReturnType>,
}

rt::derives!([ReturnType: Copy] RawMachineAssemblerTester<ReturnType>, base_call_helper: CallHelper<ReturnType>);

impl RawMachineAssemblerTester<bool> {
    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<bool>::construct(
            self,
            isolate,
            CSignature::make_with_2_params(zone, machine_type_for_c_bool(), p, p_2).cast(),
        );
        rt::base_after!(self.p(), CallHelper<bool>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_2_params(zone, machine_type_for_c_bool(), p, p_2).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_BOOL_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<f64>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_f64()).cast());
        rt::base_after!(self.p(), CallHelper<f64>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_f64()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_10_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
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
            self,
            isolate,
            CSignature::make_with_10_params(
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
            )
            .cast(),
        );
        rt::base_after!(self.p(), CallHelper<f64>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_10_params(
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
                )
                .cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_9_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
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
            self,
            isolate,
            CSignature::make_with_9_params(zone, machine_type_for_c_f64(), p, p_2, p_3, p_4, p_5, p_6, p_7, p_8, p_9)
                .cast(),
        );
        rt::base_after!(self.p(), CallHelper<f64>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_9_params(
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
                )
                .cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_8_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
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
            self,
            isolate,
            CSignature::make_with_8_params(zone, machine_type_for_c_f64(), p, p_2, p_3, p_4, p_5, p_6, p_7, p_8).cast(),
        );
        rt::base_after!(self.p(), CallHelper<f64>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_8_params(zone, machine_type_for_c_f64(), p, p_2, p_3, p_4, p_5, p_6, p_7, p_8)
                    .cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<f64>::construct(
            self,
            isolate,
            CSignature::make_with_2_params(zone, machine_type_for_c_f64(), p, p_2).cast(),
        );
        rt::base_after!(self.p(), CallHelper<f64>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_2_params(zone, machine_type_for_c_f64(), p, p_2).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<f64>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_f64(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<f64>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c_f64(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<Ptr<i32>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<Ptr<i32>>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_i32()).cast());
        rt::base_after!(self.p(), CallHelper<Ptr<i32>>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i32()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_PTR_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<i32>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_i32_i32()).cast());
        rt::base_after!(self.p(), CallHelper<i32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i32_i32()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_5_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<i32>::construct(
            self,
            isolate,
            CSignature::make_with_5_params(zone, machine_type_for_c_i32_i32(), p, p_2, p_3, p_4, p_5).cast(),
        );
        rt::base_after!(self.p(), CallHelper<i32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_5_params(zone, machine_type_for_c_i32_i32(), p, p_2, p_3, p_4, p_5).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<i32>::construct(
            self,
            isolate,
            CSignature::make_with_4_params(zone, machine_type_for_c_i32_i32(), p, p_2, p_3, p_4).cast(),
        );
        rt::base_after!(self.p(), CallHelper<i32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_4_params(zone, machine_type_for_c_i32_i32(), p, p_2, p_3, p_4).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<i32>::construct(
            self,
            isolate,
            CSignature::make_with_3_params(zone, machine_type_for_c_i32_i32(), p, p_2, p_3).cast(),
        );
        rt::base_after!(self.p(), CallHelper<i32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_3_params(zone, machine_type_for_c_i32_i32(), p, p_2, p_3).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<i32>::construct(
            self,
            isolate,
            CSignature::make_with_2_params(zone, machine_type_for_c_i32_i32(), p, p_2).cast(),
        );
        rt::base_after!(self.p(), CallHelper<i32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_2_params(zone, machine_type_for_c_i32_i32(), p, p_2).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<i32>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_i32_i32(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<i32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c_i32_i32(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn get_code(&self) -> DirectHandle<Code> {
        self.dyn_generate();
        DirectHandle::from_handle(self.code.to_handle_checked())
    }
}

impl RawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<isize>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_isize()).cast());
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_isize()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_20_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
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
            self,
            isolate,
            CSignature::make_with_20_params(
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
            )
            .cast(),
        );
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_20_params(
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
                )
                .cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_11_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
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
            self,
            isolate,
            CSignature::make_with_11_params(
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
            )
            .cast(),
        );
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_11_params(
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
                )
                .cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_10_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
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
            self,
            isolate,
            CSignature::make_with_10_params(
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
            )
            .cast(),
        );
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_10_params(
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
                )
                .cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<isize>::construct(
            self,
            isolate,
            CSignature::make_with_3_params(zone, machine_type_for_c_isize(), p, p_2, p_3).cast(),
        );
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_3_params(zone, machine_type_for_c_isize(), p, p_2, p_3).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<isize>::construct(
            self,
            isolate,
            CSignature::make_with_2_params(zone, machine_type_for_c_isize(), p, p_2).cast(),
        );
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_2_params(zone, machine_type_for_c_isize(), p, p_2).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<isize>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_isize(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<isize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c_isize(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn generate_code_isize(&self) { self.generate(); }
}

impl RawMachineAssemblerTester<i16> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<i16>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_i16()).cast());
        rt::base_after!(self.p(), CallHelper<i16>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i16()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<i8> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<i8>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_i8()).cast());
        rt::base_after!(self.p(), CallHelper<i8>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_i8()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<u8> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<u8>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_u8()).cast());
        rt::base_after!(self.p(), CallHelper<u8>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_u8()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<u32>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_u32()).cast());
        rt::base_after!(self.p(), CallHelper<u32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_u32()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<u32>::construct(
            self,
            isolate,
            CSignature::make_with_3_params(zone, machine_type_for_c_u32(), p, p_2, p_3).cast(),
        );
        rt::base_after!(self.p(), CallHelper<u32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_3_params(zone, machine_type_for_c_u32(), p, p_2, p_3).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<u32>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_u32(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<u32>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c_u32(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<usize>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_usize()).cast());
        rt::base_after!(self.p(), CallHelper<usize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_usize()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<usize>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_usize(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<usize>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c_usize(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<u16> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<u16>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_u16()).cast());
        rt::base_after!(self.p(), CallHelper<u16>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_u16()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<TaggedObject> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<TaggedObject>::construct(self, isolate, CSignature::make(zone, machine_type_for_c()).cast());
        rt::base_after!(self.p(), CallHelper<TaggedObject>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<TaggedObject>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<TaggedObject>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn check_number(&self, expected: f64, number: TaggedObject) {
        check!(
            Object::same_value(
                rt::base_after!(self.p(), CallHelper<TaggedObject>, RawMachineAssembler)
                    .isolate()
                    .factory()
                    .new_number_young(expected)
                    .deref()
                    .base,
                number
            ),
            c"Object::SameValue(*this->isolate()->factory()->NewNumber(expected), number)"
        );
    }

    #[inline]
    pub unsafe fn check_string(&self, expected: Ptr<i8>, string: TaggedObject) {
        check!(
            Object::same_value(
                TaggedObject::from_tagged_impl(
                    rt::base_after!(self.p(), CallHelper<TaggedObject>, RawMachineAssembler)
                        .isolate()
                        .factory()
                        .internalize_utf8_string(string_view::from_value(expected))
                        .deref()
                        .base
                        .base
                ),
                string
            ),
            c"Object::SameValue( *this->isolate()->factory()->InternalizeUtf8String(expected), string)"
        );
    }
}

impl RawMachineAssemblerTester<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<Ptr<rt::c_void>>::construct(
            self,
            isolate,
            CSignature::make(zone, machine_type_for_c_void()).cast(),
        );
        rt::base_after!(self.p(), CallHelper<Ptr<rt::c_void>>, RawMachineAssembler).construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_void()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_PTR_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl RawMachineAssemblerTester<()> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<()>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_void_void()).cast());
        self.p().cast::<u8>().add(size_of::<CallHelper<()>>()).cast::<RawMachineAssembler>().construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make(zone, machine_type_for_c_void_void()).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<()>::construct(
            self,
            isolate,
            CSignature::make_with_4_params(zone, machine_type_for_c_void_void(), p, p_2, p_3, p_4).cast(),
        );
        self.p().cast::<u8>().add(size_of::<CallHelper<()>>()).cast::<RawMachineAssembler>().construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_4_params(zone, machine_type_for_c_void_void(), p, p_2, p_3, p_4).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        CallHelper::<()>::construct(
            self,
            isolate,
            CSignature::make_with_3_params(zone, machine_type_for_c_void_void(), p, p_2, p_3).cast(),
        );
        self.p().cast::<u8>().add(size_of::<CallHelper<()>>()).cast::<RawMachineAssembler>().construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_3_params(zone, machine_type_for_c_void_void(), p, p_2, p_3).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        CallHelper::<()>::construct(
            self,
            isolate,
            CSignature::make_with_2_params(zone, machine_type_for_c_void_void(), p, p_2).cast(),
        );
        self.p().cast::<u8>().add(size_of::<CallHelper<()>>()).cast::<RawMachineAssembler>().construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_2_params(zone, machine_type_for_c_void_void(), p, p_2).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<()>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_void_void(), p).cast(),
        );
        self.p().cast::<u8>().add(size_of::<CallHelper<()>>()).cast::<RawMachineAssembler>().construct(
            isolate,
            zone.make_tf_graph(zone),
            Linkage::get_simplified_c_descriptor(
                zone,
                CSignature::make_with_param(zone, machine_type_for_c_void_void(), p).cast(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                    CallDescriptorFlag::InitializeRootRegister,
                ),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            ),
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE));
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
    }
}

impl<ReturnType: Copy> RawMachineAssemblerTester<ReturnType> {
    #[inline]
    pub unsafe fn destroy(&self) { CallHelper::<ReturnType>::destroy(self); }

    #[inline]
    pub unsafe fn generate_code(&self) { self.dyn_generate(); }

    #[inline]
    pub unsafe fn generate(&self) -> usize {
        if self.code.is_null() {
            let schedule = rt::base_after!(self.p(), CallHelper<ReturnType>, RawMachineAssembler).export_for_test();
            rt::object!(
                info = OptimizedCompilationInfo::construct(
                    string_view::of(c"testing"),
                    self.zone,
                    self.kind,
                    builtin::NoBuiltinId
                )
            );
            self.m().code = Pipeline::generate_code_for_testing_with_call_descriptor(
                info,
                self.isolate,
                rt::base_after!(self.p(), CallHelper<ReturnType>, RawMachineAssembler).call_descriptor(),
                rt::base_after!(self.p(), CallHelper<ReturnType>, RawMachineAssembler).graph(),
                Ptr::to(&mut AssemblerOptions::default(self.isolate)),
                schedule,
            );
        }
        self.code.to_handle_checked().instruction_start()
    }

    #[inline(always)]
    pub unsafe fn dyn_generate(&self) -> usize {
        ((*self.p().cast::<Ptr<RawMachineAssemblerTesterVtable<ReturnType>>>()).generate)(self.p().raw())
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTesterVtable<ReturnType> {
    pub destroy: unsafe fn(*mut RawMachineAssemblerTester<ReturnType>),
    pub delete: unsafe fn(*mut RawMachineAssemblerTester<ReturnType>),
    pub generate: unsafe fn(*mut RawMachineAssemblerTester<ReturnType>) -> usize,
    pub _of: PhantomData<ReturnType>,
}

impl<ReturnType: Copy> rt::Destroy for RawMachineAssemblerTester<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester<ReturnType>) {
        RawMachineAssemblerTester::<ReturnType>::destroy(&*this)
    }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_BOOL_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<bool> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_I32_PTR_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTesterVtable<Ptr<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RawMachineAssemblerTesterVtable::<Ptr<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<isize> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<i16> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<i8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<u8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<u32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<usize> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<u16> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

pub static RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTesterVtable<TaggedObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RawMachineAssemblerTesterVtable::<TaggedObject> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static RAW_MACHINE_ASSEMBLER_TESTER_VOID_PTR_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTesterVtable<Ptr<rt::c_void>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RawMachineAssemblerTesterVtable::<Ptr<rt::c_void>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable<()>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RawMachineAssemblerTesterVtable::<()> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { (*p0).generate() },
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester<ReturnType> {
    pub base: RawMachineAssemblerTester<i32>,
    pub test_graph_signature: Ptr<CSignature>,
    pub parameter_nodes: [Ptr<Node>; 4],
    pub return_parameter_index: u32,
    pub _of: PhantomData<ReturnType>,
}

rt::derives!([ReturnType: Copy] BufferedRawMachineAssemblerTester<ReturnType>, base: RawMachineAssemblerTester<i32>);

impl<ReturnType: Copy> BufferedRawMachineAssemblerTester<ReturnType> {
    #[inline]
    pub unsafe fn destroy(&self) { RawMachineAssemblerTester::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn generate(&self) -> usize { RawMachineAssemblerTester::<i32>::generate(self) }

    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn parameter(&self, index: usize) -> Ptr<Node> {
        check_gt!(arraysize!(self.parameter_nodes), index, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *self.parameter_nodes.p().cast::<Ptr<Node>>().add(index)
    }

    /// The BufferedRawMachineAssemblerTester adds a Store node to the IR graph
    /// to store the graph's return value in memory. The memory address for the
    /// Store node is provided as a parameter. By storing the return value in
    /// memory it is possible to return 64 bit values.
    #[inline]
    pub unsafe fn return_(&self, input: Ptr<Node>) {
        if machine_type_for_c().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call_2(&self) -> ReturnType
    where
        ReturnType: New,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = <ReturnType as New>::new();
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<ReturnType>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_5_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().test_graph_signature =
            CSignature::make_with_4_params(self.zone(), MachineType::Int32(), p, p_2, p_3, p_4);
        self.m().return_parameter_index = 4;
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_4_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_3_params(self.zone(), MachineType::Int32(), p, p_2, p_3);
        self.m().return_parameter_index = 3;
        let p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_3_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_2_params(self.zone(), MachineType::Int32(), p, p_2);
        self.m().return_parameter_index = 2;
        let p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<i32>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::Int32(), p);
        self.m().return_parameter_index = 1;
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_f64(&self, input: Ptr<Node>) {
        if machine_type_for_c_f64().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_f64().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call_f64(&self) -> f64 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f64>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call_f64_f64(&self, mut p: f64, mut p_2: f64, mut p_3: f64) -> f64 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f64>());
        CSignature::verify_params_f64_f64_2(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_4_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), p_3.p().cast(), return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_5_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE));
        self.m().test_graph_signature =
            CSignature::make_with_4_params(self.zone(), MachineType::Int32(), p, p_2, p_3, p_4);
        self.m().return_parameter_index = 4;
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_3_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_2_params(self.zone(), MachineType::Int32(), p, p_2);
        self.m().return_parameter_index = 2;
        let p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<i32>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::Int32(), p);
        self.m().return_parameter_index = 1;
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_f32(&self, input: Ptr<Node>) {
        if machine_type_for_c_f32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_f32().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call_f32(&self) -> f32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f32>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_4_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_3_params(self.zone(), MachineType::Int32(), p, p_2, p_3);
        self.m().return_parameter_index = 3;
        let p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_3_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_2_params(self.zone(), MachineType::Int32(), p, p_2);
        self.m().return_parameter_index = 2;
        let p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<i32>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::Int32(), p);
        self.m().return_parameter_index = 1;
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_i32(&self, input: Ptr<Node>) {
        if machine_type_for_c_i32_i32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_i32_i32().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call_i32(&self) -> i32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<i32>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call_i32_i32(&self, mut p: i32, mut p_2: i32, mut p_3: i32) -> i32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<i32>());
        CSignature::verify_params_i32_i32_i32(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_4_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), p_3.p().cast(), return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call_i32_2(&self, mut p: i32, mut p_2: i32) -> i32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<i32>());
        CSignature::verify_params_i32_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_3_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_5_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().test_graph_signature =
            CSignature::make_with_4_params(self.zone(), MachineType::Int32(), p, p_2, p_3, p_4);
        self.m().return_parameter_index = 4;
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_4_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_3_params(self.zone(), MachineType::Int32(), p, p_2, p_3);
        self.m().return_parameter_index = 3;
        let p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_3_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_2_params(self.zone(), MachineType::Int32(), p, p_2);
        self.m().return_parameter_index = 2;
        let p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<i32>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::Int32(), p);
        self.m().return_parameter_index = 1;
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_isize(&self, input: Ptr<Node>) {
        if machine_type_for_c_isize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_isize().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call_isize(&self) -> isize {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<isize>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call_isize_isize(&self, mut p: isize, mut p_2: isize, mut p_3: isize, mut p_4: isize) -> isize {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<isize>());
        CSignature::verify_params_isize_isize_2(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_5_args(
            self,
            p.p().cast(),
            p_2.p().cast(),
            p_3.p().cast(),
            p_4.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i16> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_i16(&self, input: Ptr<Node>) {
        if machine_type_for_c_i16().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_i16().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call(&self) -> i16 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i16 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<i16>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i8> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_i8(&self, input: Ptr<Node>) {
        if machine_type_for_c_i8().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_i8().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call(&self) -> i8 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i8 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<i8>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<u8> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_u8(&self, input: Ptr<Node>) {
        if machine_type_for_c_u8().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_u8().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call(&self) -> u8 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u8 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<u8>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_5_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().test_graph_signature =
            CSignature::make_with_4_params(self.zone(), MachineType::Int32(), p, p_2, p_3, p_4);
        self.m().return_parameter_index = 4;
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<i32>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::Int32(), p);
        self.m().return_parameter_index = 1;
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_u32(&self, input: Ptr<Node>) {
        if machine_type_for_c_u32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_u32().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call_u32(&self) -> u32 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<u32>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<i32>::construct_with_5_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE));
        self.m().test_graph_signature =
            CSignature::make_with_4_params(self.zone(), MachineType::Int32(), p, p_2, p_3, p_4);
        self.m().return_parameter_index = 4;
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<i32>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::Int32(), p);
        self.m().return_parameter_index = 1;
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_usize(&self, input: Ptr<Node>) {
        if machine_type_for_c_usize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_usize().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }
}

impl BufferedRawMachineAssemblerTester<u16> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_u16(&self, input: Ptr<Node>) {
        if machine_type_for_c_u16().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_u16().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call(&self) -> u16 {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u16 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<u16>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<TaggedHeapObject> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_HEAP_OBJECT_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }
}

impl BufferedRawMachineAssemblerTester<TaggedObject> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }
}

impl BufferedRawMachineAssemblerTester<TaggedSmi> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_SMI_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }
}

impl BufferedRawMachineAssemblerTester<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::Int32());
        self.m().return_parameter_index = 0;
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn return_void(&self, input: Ptr<Node>) {
        if machine_type_for_c_void().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.base_raw_machine_assembler.store(
                MachineType::PointerRepresentation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.base_raw_machine_assembler.store(
                machine_type_for_c_void().representation(),
                self.base_raw_machine_assembler.parameter(self.return_parameter_index as usize),
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        self.base_raw_machine_assembler.return_(self.base_raw_machine_assembler.int32_constant(1234));
    }

    #[inline]
    pub unsafe fn call(&self) -> Ptr<rt::c_void> {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = Ptr::<rt::c_void>::null();
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<Ptr<rt::c_void>>());
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_arg_3(self, return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn call_3<Params0: Copy, Params1: Copy>(&self, mut p: Params0, mut p_2: Params1) -> f64
    where
        CSignature: call_tester::VerifyParams_3<Params0, Params1>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f64>());
        <CSignature as call_tester::VerifyParams_3<Params0, Params1>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_3_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0) -> f64
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f64>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(
            self,
            p.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_f64_2<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: f64, mut p_4: f64) -> f64
    where
        CSignature: VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f64>());
        <CSignature as VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_5_args(
            self,
            p.p().cast(),
            p_2.p().cast(),
            p_3.p().cast(),
            p_4.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0) -> f32
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f32>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(
            self,
            p.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_3<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0) -> f32
    where
        CSignature: VerifyParams_6<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f32>());
        <CSignature as VerifyParams_6<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_3_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call_f32_2<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: f32, mut p_4: f32) -> f32
    where
        CSignature: VerifyParams_2<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<f32>());
        <CSignature as VerifyParams_2<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_5_args(
            self,
            p.p().cast(),
            p_2.p().cast(),
            p_3.p().cast(),
            p_4.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0) -> i32
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: i32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<i32>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(
            self,
            p.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<isize> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0) -> isize
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<isize>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(
            self,
            p.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_isize_2<Params1: Copy>(&self, mut p: isize, mut p_2: Params1) -> isize
    where
        CSignature: call_tester::VerifyParams_3<isize, Params1>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<isize>());
        <CSignature as call_tester::VerifyParams_3<isize, Params1>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_3_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), return_value.p().cast());
        return_value
    }

    #[inline]
    pub unsafe fn call_3<Params2: Copy>(&self, mut p: isize, mut p_2: isize, mut p_3: Params2) -> isize
    where
        CSignature: VerifyParams_4<Params2>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: isize = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<isize>());
        <CSignature as VerifyParams_4<Params2>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_4_args::<
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            Ptr<rt::c_void>,
            *mut rt::c_void,
            *mut rt::c_void,
            *mut rt::c_void,
        >(self, p.p().cast(), p_2.p().cast(), p_3.p().cast(), return_value.p().cast());
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0) -> u32
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<u32>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(
            self,
            p.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_i32<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: i32, mut p_4: i32) -> u32
    where
        CSignature: VerifyParams_3<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<u32>());
        <CSignature as VerifyParams_3<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_5_args(
            self,
            p.p().cast(),
            p_2.p().cast(),
            p_3.p().cast(),
            p_4.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }
}

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0) -> usize
    where
        CSignature: call_tester::VerifyParams<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: usize = 0;
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<usize>());
        <CSignature as call_tester::VerifyParams<Params0>>::verify_params(self.test_graph_signature.cast());
        CallHelper::<i32>::call_with_2_args::<Ptr<rt::c_void>, *mut rt::c_void>(
            self,
            p.p().cast(),
            return_value.p().cast(),
        );
        return_value
    }

    #[inline]
    pub unsafe fn call_usize<Params0: Copy>(
        &self,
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
        mem_copy(return_value.p().cast(), zap_data.p().cast(), size_of::<usize>());
        <CSignature as call_tester::VerifyParams_2<Params0, usize, usize>>::verify_params(
            self.test_graph_signature.cast(),
        );
        CallHelper::<i32>::call_with_5_args(
            self,
            p.p().cast(),
            p_2.p().cast(),
            p_3.p().cast(),
            p_4.p().cast(),
            return_value.p().cast(),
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
    pub _of: PhantomData<ReturnType>,
}

impl<ReturnType: Copy> rt::Destroy for BufferedRawMachineAssemblerTester<ReturnType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<ReturnType>) {
        BufferedRawMachineAssemblerTester::<ReturnType>::destroy(&*this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<f64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<f32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_ISIZE_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<isize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I16_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<i16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_I8_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U8_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U16_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_HEAP_OBJECT_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<TaggedHeapObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<TaggedHeapObject> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<TaggedObject>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<TaggedObject> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_SMI_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<TaggedSmi>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<TaggedSmi> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVtable<Ptr<rt::c_void>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVtable::<Ptr<rt::c_void>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
        _of: PhantomData,
    },
},));

rt::forward!(BufferedRawMachineAssemblerTester<f64> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<i32> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<isize> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<i16> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<i8> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<u16> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<TaggedHeapObject> as atomic_load_store_codegen_unittest::Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<TaggedObject> as atomic_load_store_codegen_unittest::Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<TaggedSmi> as atomic_load_store_codegen_unittest::Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<Ptr<rt::c_void>> as Construct: construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(BufferedRawMachineAssemblerTester<f64> as Return: return_(&self, input: Ptr<Node>) = Self::return_f64);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as Return: return_(&self, input: Ptr<Node>) = Self::return_f32);
rt::forward!(BufferedRawMachineAssemblerTester<i32> as Return: return_(&self, input: Ptr<Node>) = Self::return_i32);
rt::forward!(BufferedRawMachineAssemblerTester<isize> as Return: return_(&self, input: Ptr<Node>) = Self::return_isize);
rt::forward!(BufferedRawMachineAssemblerTester<i16> as Return: return_(&self, input: Ptr<Node>) = Self::return_i16);
rt::forward!(BufferedRawMachineAssemblerTester<i8> as Return: return_(&self, input: Ptr<Node>) = Self::return_i8);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Return: return_(&self, input: Ptr<Node>) = Self::return_u32);
rt::forward!(BufferedRawMachineAssemblerTester<usize> as Return: return_(&self, input: Ptr<Node>) = Self::return_usize);
rt::forward!(BufferedRawMachineAssemblerTester<u16> as Return: return_(&self, input: Ptr<Node>) = Self::return_u16);
rt::forward!(BufferedRawMachineAssemblerTester<Ptr<rt::c_void>> as Return: return_(&self, input: Ptr<Node>) = Self::return_void);

pub trait VerifyParams_4<Params2>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams<Params0>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_2<Params0>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_3<Params0>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

rt::forward!(BufferedRawMachineAssemblerTester<f64> as Call<f64>: call(&self) -> f64 = Self::call_f64);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as Call<f32>: call(&self) -> f32 = Self::call_f32);
rt::forward!(BufferedRawMachineAssemblerTester<i32> as Call<i32>: call(&self) -> i32 = Self::call_i32);
rt::forward!(BufferedRawMachineAssemblerTester<isize> as Call<isize>: call(&self) -> isize = Self::call_isize);
rt::forward!(BufferedRawMachineAssemblerTester<i16> as Call<i16>: call(&self) -> i16 = Self::call);
rt::forward!(BufferedRawMachineAssemblerTester<i8> as Call<i8>: call(&self) -> i8 = Self::call);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Call<u32>: call(&self) -> u32 = Self::call_u32);
rt::forward!(BufferedRawMachineAssemblerTester<u16> as Call<u16>: call(&self) -> u16 = Self::call);
rt::forward!(BufferedRawMachineAssemblerTester<Ptr<rt::c_void>> as Call<Ptr<rt::c_void>>: call(&self) -> Ptr<rt::c_void> = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTesterVoid {
    pub base: RawMachineAssemblerTester<()>,
    pub test_graph_signature: Ptr<CSignature>,
    pub parameter_nodes: [Ptr<Node>; 4],
}

rt::derives!(BufferedRawMachineAssemblerTesterVoid, base: RawMachineAssemblerTester<()>);

impl BufferedRawMachineAssemblerTesterVoid {
    #[inline]
    pub unsafe fn destroy(&self) { RawMachineAssemblerTester::<()>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<()>::construct(self, isolate, zone);
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE));
        self.m().test_graph_signature = CSignature::make(self.zone(), MachineType::None_());
        let p_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        RawMachineAssemblerTester::<()>::construct_with_4_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE));
        self.m().test_graph_signature =
            CSignature::make_with_4_params(self.zone(), MachineType::None_(), p, p_2, p_3, p_4);
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        RawMachineAssemblerTester::<()>::construct_with_3_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_3_params(self.zone(), MachineType::None_(), p, p_2, p_3);
        let p_arr = array::<MachineType, 3> { __elems: [p, p_2, p_3] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        p: MachineType,
        p_2: MachineType,
    ) {
        RawMachineAssemblerTester::<()>::construct_with_2_args(
            self,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_2_params(self.zone(), MachineType::None_(), p, p_2);
        let p_arr = array::<MachineType, 2> { __elems: [p, p_2] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        RawMachineAssemblerTester::<()>::construct_with_arg(self, isolate, zone, MachineType::Pointer());
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE));
        self.m().test_graph_signature = CSignature::make_with_param(self.zone(), MachineType::None_(), p);
        let p_arr = array::<MachineType, 1> { __elems: [p] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<Ptr<Node>>().add(i).m() =
                self.base_raw_machine_assembler.load(*p_arr.index_mut(i), self.base_raw_machine_assembler.parameter(i));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn generate(&self) -> usize { RawMachineAssemblerTester::<()>::generate(self) }

    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn parameter(&self, index: usize) -> Ptr<Node> {
        check_gt!(arraysize!(self.parameter_nodes), index, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *self.parameter_nodes.p().cast::<Ptr<Node>>().add(index)
    }

    #[inline]
    pub unsafe fn call_void(&self) {
        CSignature::verify_params_machine_signature(self.test_graph_signature.cast());
        CallHelper::<()>::call_void(self);
    }

    #[inline]
    pub unsafe fn call_f64(&self, mut p: f64) {
        CSignature::verify_params_f64_machine_signature(self.test_graph_signature.cast());
        CallHelper::<()>::call_with_arg_3(self, p.p().cast());
    }

    #[inline]
    pub unsafe fn call_with_4_args(&self, mut p: isize, mut p_2: isize, mut p_3: isize, mut p_4: isize) {
        CSignature::verify_params_isize_isize_2(self.test_graph_signature.cast());
        CallHelper::<()>::call_with_4_args_2(self, p.p().cast(), p_2.p().cast(), p_3.p().cast(), p_4.p().cast());
    }

    #[inline]
    pub unsafe fn call_with_3_args(&self, mut p: isize, mut p_2: isize, mut p_3: isize) {
        CSignature::verify_params_isize_isize_3(self.test_graph_signature.cast());
        CallHelper::<()>::call_with_3_args_2(self, p.p().cast(), p_2.p().cast(), p_3.p().cast());
    }

    #[inline]
    pub unsafe fn call_with_2_args(&self, mut p: isize, mut p_2: isize) {
        CSignature::verify_params_isize_machine_signature_isize(self.test_graph_signature.cast());
        CallHelper::<()>::call_with_2_args(self, p.p().cast(), p_2.p().cast());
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
        BufferedRawMachineAssemblerTesterVoid::destroy(&*this)
    }
}

pub static BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_VOID_2_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTesterVoidVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedRawMachineAssemblerTesterVoidVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        generate: |p0| unsafe { (*p0).generate() },
    },
},));

pub const CHECK_VALUE: i32 = -1715540530;

/// TODO(titzer): use the C-style calling convention, or any register-based
/// calling convention for binop tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopTester<CType, const USE_RESULT_BUFFER: bool> {
    pub t: Ptr<RawMachineAssemblerTester<i32>>,
    pub param0: Ptr<Node>,
    pub param1: Ptr<Node>,
    pub type_: MachineType,
    pub p0: CType,
    pub p1: CType,
    pub result: CType,
}

impl BinopTester<f64, true> {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>, type_: MachineType) {
        self.m().t = tester;
        self.m().param0 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p0.p().cast(),
            type_,
            0,
        );
        self.m().param1 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p1.p().cast(),
            type_,
            0,
        );
        self.m().type_ = type_;
        self.m().p0 = 0.0;
        self.m().p1 = 0.0;
        self.m().result = 0.0;
    }
}

impl BinopTester<f32, true> {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>, type_: MachineType) {
        self.m().t = tester;
        self.m().param0 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p0.p().cast(),
            type_,
            0,
        );
        self.m().param1 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p1.p().cast(),
            type_,
            0,
        );
        self.m().type_ = type_;
        self.m().p0 = 0.0;
        self.m().p1 = 0.0;
        self.m().result = 0.0;
    }
}

impl BinopTester<i32, false> {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>, type_: MachineType) {
        self.m().t = tester;
        self.m().param0 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p0.p().cast(),
            type_,
            0,
        );
        self.m().param1 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p1.p().cast(),
            type_,
            0,
        );
        self.m().type_ = type_;
        self.m().p0 = 0;
        self.m().p1 = 0;
        self.m().result = 0;
    }

    #[inline]
    pub unsafe fn call(&self, a0: i32, a1: i32) -> i32 {
        self.m().p0 = a0;
        self.m().p1 = a1;
        self.t.call()
    }
}

impl BinopTester<isize, false> {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>, type_: MachineType) {
        self.m().t = tester;
        self.m().param0 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p0.p().cast(),
            type_,
            0,
        );
        self.m().param1 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p1.p().cast(),
            type_,
            0,
        );
        self.m().type_ = type_;
        self.m().p0 = 0;
        self.m().p1 = 0;
        self.m().result = 0;
    }

    #[inline]
    pub unsafe fn call(&self, a0: isize, a1: isize) -> isize {
        self.m().p0 = a0;
        self.m().p1 = a1;
        self.t.call() as isize
    }
}

impl BinopTester<u32, false> {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>, type_: MachineType) {
        self.m().t = tester;
        self.m().param0 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p0.p().cast(),
            type_,
            0,
        );
        self.m().param1 = rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
            self.p1.p().cast(),
            type_,
            0,
        );
        self.m().type_ = type_;
        self.m().p0 = 0;
        self.m().p1 = 0;
        self.m().result = 0;
    }
}

impl<CType: Copy> BinopTester<CType, true> {
    #[inline]
    pub unsafe fn call(&self, a0: CType, a1: CType) -> CType {
        self.m().p0 = a0;
        self.m().p1 = a1;
        let _cmp = CHECK_VALUE == self.t.call();
        rt::check!(_cmp, v8_fatal, c"CHECK_VALUE == T->Call()");
        self.result
    }

    #[inline]
    pub unsafe fn add_return(&self, val: Ptr<Node>) {
        rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).store_node(
            self.type_.representation(),
            rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).pointer_constant(self.result.p().cast()),
            rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).int32_constant(0),
            val,
            WriteBarrierKind::NoWriteBarrier,
        );
        rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler)
            .return_(rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).int32_constant(CHECK_VALUE));
    }
}

impl<CType: Copy> BinopTester<CType, false> {
    #[inline]
    pub unsafe fn add_return(&self, val: Ptr<Node>) {
        rt::base_after!(self.t, CallHelper<i32>, RawMachineAssembler).return_(val);
    }
}

/// A helper class for testing code sequences that take two int parameters and
/// return an int value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopTester {
    pub base: BinopTester<i32, false>,
}

rt::derives!(Int32BinopTester, base: BinopTester<i32, false>);

impl Int32BinopTester {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>) {
        BinopTester::<i32, false>::construct(self, tester, MachineType::Int32());
    }
}

/// A helper class for testing code sequences that take two int parameters and
/// return an int value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64BinopTester {
    pub base: BinopTester<isize, false>,
}

rt::derives!(Int64BinopTester, base: BinopTester<isize, false>);

impl Int64BinopTester {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>) {
        BinopTester::<isize, false>::construct(self, tester, MachineType::Int64());
    }
}

/// A helper class for testing code sequences that take two uint parameters and
/// return an uint value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32BinopTester {
    pub base: BinopTester<u32, false>,
}

rt::derives!(Uint32BinopTester, base: BinopTester<u32, false>);

impl Uint32BinopTester {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>) {
        BinopTester::<u32, false>::construct(self, tester, MachineType::Uint32());
    }

    #[inline]
    pub unsafe fn call(&self, a0: u32, a1: u32) -> u32 {
        self.m().p0 = a0;
        self.m().p1 = a1;
        self.t.call() as u32
    }
}

/// A helper class for testing code sequences that take two float parameters and
/// return a float value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32BinopTester {
    pub base: BinopTester<f32, true>,
}

rt::derives!(Float32BinopTester, base: BinopTester<f32, true>);

impl Float32BinopTester {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>) {
        BinopTester::<f32, true>::construct(self, tester, MachineType::Float32());
    }
}

/// A helper class for testing code sequences that take two double parameters and
/// return a double value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64BinopTester {
    pub base: BinopTester<f64, true>,
}

rt::derives!(Float64BinopTester, base: BinopTester<f64, true>);

impl Float64BinopTester {
    #[inline]
    pub unsafe fn construct(&self, tester: Ptr<RawMachineAssemblerTester<i32>>) {
        BinopTester::<f64, true>::construct(self, tester, MachineType::Float64());
    }
}

/// A helper class for integer binary operations. Wraps a machine opcode and
/// provides evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntBinopWrapper<T> {
    pub opcode: IrOpcodeValue,
    pub _of: PhantomData<T>,
}

impl<T: Copy> IntBinopWrapper<T> {
    #[inline]
    pub unsafe fn new(op: IrOpcodeValue) -> Self { Self { opcode: op, _of: PhantomData } }

    #[inline]
    pub unsafe fn op(self, machine: Ptr<MachineOperatorBuilder>) -> Ptr<Operator> {
        match self.opcode {
            IrOpcodeValue::Int32Add => machine.int32_add(),
            IrOpcodeValue::Int32Sub => machine.int32_sub(),
            IrOpcodeValue::Int32Mul => machine.int32_mul(),
            IrOpcodeValue::Word32And => machine.word32_and(),
            IrOpcodeValue::Word32Or => machine.word32_or(),
            IrOpcodeValue::Word32Xor => machine.word32_xor(),
            IrOpcodeValue::Int64Add => machine.int64_add(),
            IrOpcodeValue::Int64Sub => machine.int64_sub(),
            IrOpcodeValue::Int64Mul => machine.int64_mul(),
            IrOpcodeValue::Word64And => machine.word64_and(),
            IrOpcodeValue::Word64Or => machine.word64_or(),
            IrOpcodeValue::Word64Xor => machine.word64_xor(),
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
    pub unsafe fn make_node(self, m: Ptr<RawMachineAssemblerTester<i32>>, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).add_node_with_n1_with_arg(
            self.op(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).machine()),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn op(self, machine: Ptr<MachineOperatorBuilder>) -> Ptr<Operator> {
        match self.opcode {
            IrOpcodeValue::Word32Equal => machine.word32_equal(),
            IrOpcodeValue::Int32LessThan => machine.int32_less_than(),
            IrOpcodeValue::Int32LessThanOrEqual => machine.int32_less_than_or_equal(),
            IrOpcodeValue::Uint32LessThan => machine.uint32_less_than(),
            IrOpcodeValue::Uint32LessThanOrEqual => machine.uint32_less_than_or_equal(),
            IrOpcodeValue::Word64Equal => machine.word64_equal(),
            IrOpcodeValue::Int64LessThan => machine.int64_less_than(),
            IrOpcodeValue::Int64LessThanOrEqual => machine.int64_less_than_or_equal(),
            IrOpcodeValue::Uint64LessThan => machine.uint64_less_than(),
            IrOpcodeValue::Uint64LessThanOrEqual => machine.uint64_less_than_or_equal(),
            IrOpcodeValue::Float64Equal => machine.float64_equal(),
            IrOpcodeValue::Float64LessThan => machine.float64_less_than(),
            IrOpcodeValue::Float64LessThanOrEqual => machine.float64_less_than_or_equal(),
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
    pub vptr: Ptr<rt::Table>,
}

impl BinopGen {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BINOP_GEN_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn gen_(&self, m: Ptr<RawMachineAssemblerTester<i32>>, a: Ptr<Node>, b: Ptr<Node>) {
        ((*self.p().cast::<Ptr<BinopGenVtable>>()).gen_)(self.p().raw(), m.raw(), a.raw(), b.raw())
    }

    #[inline(always)]
    pub unsafe fn expected(&self, a: i32, b: i32) -> i32 {
        ((*self.p().cast::<Ptr<BinopGenVtable>>()).expected)(self.p().raw(), a, b)
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    type_info: ptr::null(),
    slots: BinopGenVtable {
        gen_: |p0, p1, p2, p3| rt::pure_virtual(),
        expected: |p0, p1, p2| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A helper class to generate various combination of input shape combinations
/// and run the generated code to ensure it produces the correct results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopInputShapeTester {
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub gen_: Ptr<BinopGen>,
    pub input_a: i32,
    pub input_b: i32,
}

impl Int32BinopInputShapeTester {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, zone: Ptr<Zone>, g: Ptr<BinopGen>) -> Self {
        Self { isolate, zone, gen_: g, input_a: 0, input_b: 0 }
    }
}

/// Mostly same as CHECK_EQ() but customized for compressed tagged values.
#[inline]
pub unsafe fn check_eq_f64(in_value: f64, out_value: f64) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_f32(in_value: f32, out_value: f32) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_i32(in_value: i32, out_value: i32) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_isize(in_value: isize, out_value: isize) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_i16(in_value: i16, out_value: i16) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_i8(in_value: i8, out_value: i8) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_u8(in_value: u8, out_value: u8) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_u32(in_value: u32, out_value: u32) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_u16(in_value: u16, out_value: u16) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

#[inline]
pub unsafe fn check_eq_void(in_value: Ptr<rt::c_void>, out_value: Ptr<rt::c_void>) {
    check_eq!(in_value, out_value, c"in_value == out_value");
}

rt::forward!(f64 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_f64);
rt::forward!(f32 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_f32);
rt::forward!(i32 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_i32);
rt::forward!(isize as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_isize);
rt::forward!(i16 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_i16);
rt::forward!(i8 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_i8);
rt::forward!(u32 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_u32);
rt::forward!(u16 as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_u16);
rt::forward!(Ptr<rt::c_void> as CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_void);

/// Specializations for checking the result of compressing store.
#[inline]
pub unsafe fn check_eq_object(in_value: TaggedObject, out_value: TaggedObject) {
    // Compare only lower 32-bits of the value because tagged load/stores are
    // 32-bit operations anyway.
    check_eq!(
        in_value.ptr() as u32,
        out_value.ptr() as u32,
        c"static_cast<Tagged_t>(in_value.ptr()) == static_cast<Tagged_t>(out_value.ptr())"
    );
}

rt::forward!(TaggedObject as atomic_load_store_codegen_unittest::CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_object);

#[inline]
pub unsafe fn check_eq_heap_object(in_value: TaggedHeapObject, out_value: TaggedHeapObject) {
    check_eq_object(TaggedObject::from_tagged_impl(in_value.base), TaggedObject::from_tagged_impl(out_value.base));
}

rt::forward!(TaggedHeapObject as atomic_load_store_codegen_unittest::CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_heap_object);

#[inline]
pub unsafe fn check_eq_smi(in_value: TaggedSmi, out_value: TaggedSmi) {
    check_eq_object(TaggedObject::from_tagged_impl(in_value.base), TaggedObject::from_tagged_impl(out_value.base));
}

rt::forward!(TaggedSmi as atomic_load_store_codegen_unittest::CheckEq: check_eq(in_value: Self, out_value: Self) = check_eq_smi);

impl Int32BinopInputShapeTester {
    pub unsafe fn test_all_input_shapes(&self) {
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
                    m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                        self.isolate,
                        self.zone,
                        MachineType::Int32(),
                        MachineType::Int32()
                    )
                );
                let p0 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0);
                let p1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(1);
                // left = Parameter | Load | Constant
                let n0: Ptr<Node> = if i == -2 {
                    p0
                } else if i == -1 {
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                        self.input_a.p().cast(),
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(*inputs.index(i as usize))
                };
                // right = Parameter | Load | Constant
                let n1: Ptr<Node> = if j == -2 {
                    p1
                } else if j == -1 {
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).load_from_pointer(
                        self.input_b.p().cast(),
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(*inputs.index(j as usize))
                };
                self.gen_.gen_(m, n0, n1);
                if i >= 0 {
                    self.m().input_a = *inputs.index(i as usize);
                    self.run_right(m);
                } else if j >= 0 {
                    self.m().input_b = *inputs.index(j as usize);
                    self.run_left(m);
                } else {
                    self.run(m);
                }
            }
        }
    }

    pub unsafe fn run(&self, m: Ptr<RawMachineAssemblerTester<i32>>) {
        let range = ValueHelper::int32_vector();
        for pl in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for pr in rt::values(range_2.begin(), range_2.end()) {
                self.m().input_a = pl;
                self.m().input_b = pr;
                let expect = self.gen_.expected(self.input_a, self.input_b);
                check_eq!(
                    expect,
                    m.call_with_2_args::<i32, i32>(self.input_a, self.input_b),
                    c"expect == m->Call(input_a, input_b)"
                );
            }
        }
    }

    pub unsafe fn run_left(&self, m: Ptr<RawMachineAssemblerTester<i32>>) {
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            self.m().input_a = i as i32;
            let expect = self.gen_.expected(self.input_a, self.input_b);
            check_eq!(
                expect,
                m.call_with_2_args::<i32, i32>(self.input_a, self.input_b),
                c"expect == m->Call(input_a, input_b)"
            );
        }
    }

    pub unsafe fn run_right(&self, m: Ptr<RawMachineAssemblerTester<i32>>) {
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            self.m().input_b = i as i32;
            let expect = self.gen_.expected(self.input_a, self.input_b);
            check_eq!(
                expect,
                m.call_with_2_args::<i32, i32>(self.input_a, self.input_b),
                c"expect == m->Call(input_a, input_b)"
            );
        }
    }
}
