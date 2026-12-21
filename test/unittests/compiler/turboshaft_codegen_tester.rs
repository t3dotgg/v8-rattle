// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-codegen-tester.cc, test/unittests/compiler/turboshaft-codegen-tester.h

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::lib::array::array;
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_eq, check_gt, unreachable};
use crate::src::base::macros::arraysize;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{NO_SOURCE_POSITION, ZAP_VALUE};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
};
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin};
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester;
use crate::test_::common::c_signature::{
    CSignature, machine_type_for_c_f32, machine_type_for_c_f64, machine_type_for_c_i32_i32, machine_type_for_c_u32,
    machine_type_for_c_usize,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{VerifyParams, VerifyParams_2, VerifyParams_3};
use crate::test_::unittests::compiler::turboshaft_select_combine_unittest::Return;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLoadStoreSimplificationReducer_2;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHolder {
    pub isolate: Ptr<Isolate>,
    pub graph_zone: Ptr<Zone>,
    pub info: Ptr<OptimizedCompilationInfo>,
    /// zone_stats must be destroyed after pipeline_data, so it's declared
    /// before.
    pub zone_stats: ZoneStats,
    pub ts_pipeline_data: PipelineData,
    pub descriptor: Ptr<CallDescriptor>,
}

impl DataHolder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.ts_pipeline_data.destroy();
        self.zone_stats.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, return_type: MachineType) {
        self.m().isolate = isolate;
        self.m().graph_zone = zone;
        self.m().info = zone.make_optimized_compilation_info(
            string_view::of(c"testing"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.zone_stats.construct(isolate.allocator());
        self.ts_pipeline_data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::JS,
            isolate,
            self.info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make(zone, return_type).cast(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.ts_pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn construct_with_5_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        return_type: MachineType,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        self.m().isolate = isolate;
        self.m().graph_zone = zone;
        self.m().info = zone.make_optimized_compilation_info(
            string_view::of(c"testing"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.zone_stats.construct(isolate.allocator());
        self.ts_pipeline_data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::JS,
            isolate,
            self.info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_with_5_params(zone, return_type, p, p_2, p_3, p_4, p_5).cast(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.ts_pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn construct_with_4_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        return_type: MachineType,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
        p_4: MachineType,
    ) {
        self.m().isolate = isolate;
        self.m().graph_zone = zone;
        self.m().info = zone.make_optimized_compilation_info(
            string_view::of(c"testing"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.zone_stats.construct(isolate.allocator());
        self.ts_pipeline_data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::JS,
            isolate,
            self.info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_with_4_params(zone, return_type, p, p_2, p_3, p_4).cast(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.ts_pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn construct_with_3_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        return_type: MachineType,
        p: MachineType,
        p_2: MachineType,
        p_3: MachineType,
    ) {
        self.m().isolate = isolate;
        self.m().graph_zone = zone;
        self.m().info = zone.make_optimized_compilation_info(
            string_view::of(c"testing"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.zone_stats.construct(isolate.allocator());
        self.ts_pipeline_data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::JS,
            isolate,
            self.info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_with_3_params(zone, return_type, p, p_2, p_3).cast(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.ts_pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn construct_with_2_args(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        return_type: MachineType,
        p: MachineType,
        p_2: MachineType,
    ) {
        self.m().isolate = isolate;
        self.m().graph_zone = zone;
        self.m().info = zone.make_optimized_compilation_info(
            string_view::of(c"testing"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.zone_stats.construct(isolate.allocator());
        self.ts_pipeline_data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::JS,
            isolate,
            self.info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_with_2_params(zone, return_type, p, p_2).cast(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.ts_pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn construct_with_arg(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        return_type: MachineType,
        p: MachineType,
    ) {
        self.m().isolate = isolate;
        self.m().graph_zone = zone;
        self.m().info = zone.make_optimized_compilation_info(
            string_view::of(c"testing"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        self.zone_stats.construct(isolate.allocator());
        self.ts_pipeline_data.construct(
            self.zone_stats.p(),
            TurboshaftPipelineKind::JS,
            isolate,
            self.info,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            NO_SOURCE_POSITION,
        );
        self.m().descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_with_param(zone, return_type, p).cast(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.ts_pipeline_data.initialize_graph_component(Ptr::null(), GraphOrigin::PureTurboshaft);
    }

    #[inline]
    pub unsafe fn ts_pipeline_data(&self) -> Ptr<PipelineData> { self.ts_pipeline_data.p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph_zone }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<Graph> { self.ts_pipeline_data.graph() }

    #[inline]
    pub unsafe fn call_descriptor(&self) -> Ptr<CallDescriptor> { self.descriptor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester<ReturnType> {
    pub base_call_helper: CallHelper<ReturnType>,
    pub base_data_holder: DataHolder,
    pub base_assembler: AssemblerLoadStoreSimplificationReducer_2,
    pub kind: CodeKind,
    pub code: MaybeHandle<Code>,
    pub _of: PhantomData<ReturnType>,
}

rt::derives!([ReturnType: Copy] RawMachineAssemblerTester<ReturnType>, base_call_helper: CallHelper<ReturnType>);

impl RawMachineAssemblerTester<i32> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        CallHelper::<i32>::construct(self, isolate, CSignature::make(zone, machine_type_for_c_i32_i32()).cast());
        rt::base_after!(self.p(), CallHelper<i32>, DataHolder).construct(isolate, zone, machine_type_for_c_i32_i32());
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.base_assembler.construct(
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).ts_pipeline_data(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).zone(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
        self.init();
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
        rt::base_after!(self.p(), CallHelper<i32>, DataHolder).construct_with_5_args(
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
            p_2,
            p_3,
            p_4,
            p_5,
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.base_assembler.construct(
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).ts_pipeline_data(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).zone(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
        self.init();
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
        rt::base_after!(self.p(), CallHelper<i32>, DataHolder).construct_with_3_args(
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
            p_2,
            p_3,
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.base_assembler.construct(
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).ts_pipeline_data(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).zone(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
        self.init();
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
        rt::base_after!(self.p(), CallHelper<i32>, DataHolder).construct_with_2_args(
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
            p_2,
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.base_assembler.construct(
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).ts_pipeline_data(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).zone(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_arg(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, p: MachineType) {
        CallHelper::<i32>::construct(
            self,
            isolate,
            CSignature::make_with_param(zone, machine_type_for_c_i32_i32(), p).cast(),
        );
        rt::base_after!(self.p(), CallHelper<i32>, DataHolder).construct_with_arg(
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.base_assembler.construct(
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).ts_pipeline_data(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<i32>, DataHolder).zone(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE));
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
        self.init();
    }

    #[inline]
    pub unsafe fn pointer_constant(&self, value: Ptr<rt::c_void>) -> OpIndex {
        self.base_assembler.base_reducer_stack.int_ptr_constant(value.raw() as usize as isize).base
    }

    #[inline]
    pub unsafe fn load_from_pointer(&self, address: Ptr<rt::c_void>, type_: MachineType, offset: i32) -> OpIndex {
        self.base_assembler.base_reducer_stack.load(
            self.pointer_constant(address),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::from_machine_type(type_),
            offset,
        )
    }

    #[inline]
    pub unsafe fn load(&self, type_: MachineType, base: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        self.base_assembler.base_reducer_stack.load(base, LoadOpKind::raw_aligned(), mem_rep, 0)
    }

    #[inline]
    pub unsafe fn store_to_pointer(&self, address: Ptr<rt::c_void>, rep: MachineRepresentation, value: OpIndex) {
        // Otherwise, we can use an offset instead of an Index.
        self.base_assembler.base_reducer_stack.store(
            self.pointer_constant(address),
            value,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::from_machine_representation(rep),
            WriteBarrierKind::NoWriteBarrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn store(
        &self,
        rep: MachineRepresentation,
        base: OpIndex,
        value: OpIndex,
        write_barrier: WriteBarrierKind,
    ) {
        let mem_rep = MemoryRepresentation::from_machine_representation(rep);
        self.base_assembler.base_reducer_stack.store(
            base,
            value,
            LoadOpKind::raw_aligned(),
            mem_rep,
            write_barrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn int32_greater_than(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_assembler.base_reducer_stack.int32_less_than(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn uint32_greater_than_or_equal(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_assembler.base_reducer_stack.uint32_less_than_or_equal(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }
}

impl RawMachineAssemblerTester<u32> {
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
        CallHelper::<u32>::construct(
            self,
            isolate,
            CSignature::make_with_4_params(zone, machine_type_for_c_u32(), p, p_2, p_3, p_4).cast(),
        );
        rt::base_after!(self.p(), CallHelper<u32>, DataHolder).construct_with_4_args(
            isolate,
            zone,
            machine_type_for_c_u32(),
            p,
            p_2,
            p_3,
            p_4,
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.base_assembler.construct(
            rt::base_after!(self.p(), CallHelper<u32>, DataHolder).ts_pipeline_data(),
            rt::base_after!(self.p(), CallHelper<u32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<u32>, DataHolder).graph(),
            rt::base_after!(self.p(), CallHelper<u32>, DataHolder).zone(),
        );
        self.m().vptr = Ptr::new(rt::table!(RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE));
        self.m().kind = CodeKind::FOR_TESTING;
        self.m().code = MaybeHandle::<Code>::new();
        self.init();
    }
}

impl<ReturnType: Copy> RawMachineAssemblerTester<ReturnType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_assembler.destroy();
        rt::base_after!(self.p(), CallHelper<ReturnType>, DataHolder).destroy();
        CallHelper::<ReturnType>::destroy(self);
    }

    #[inline]
    pub unsafe fn parameter(&self, i: i32) -> OpIndex {
        self.base_assembler.base_reducer_stack.parameter_register_representation(
            i,
            RegisterRepresentation::from_machine_type(
                rt::base_after!(self.p(), CallHelper<ReturnType>, DataHolder)
                    .call_descriptor()
                    .get_parameter_type(i as usize),
            ),
            Ptr::null(),
        )
    }

    #[inline]
    pub unsafe fn int32_greater_than_or_equal(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_assembler.base_reducer_stack.int32_less_than_or_equal(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn uint32_greater_than(&self, a: V<Word32>, b: V<Word32>) -> V<Word32> {
        self.base_assembler.base_reducer_stack.uint32_less_than(ConstOrV::from_v(b), ConstOrV::from_v(a))
    }

    #[inline]
    pub unsafe fn generate(&self) -> usize {
        if self.code.is_null() {
            self.m().code = Pipeline::generate_turboshaft_code_for_testing(
                rt::base_after!(self.p(), CallHelper<ReturnType>, DataHolder).call_descriptor(),
                rt::base_after!(self.p(), CallHelper<ReturnType>, DataHolder).ts_pipeline_data(),
            );
        }
        self.code.to_handle_checked().instruction_start()
    }

    #[inline]
    pub unsafe fn init(&self) {
        // We bind a block right at the start so that the test can start emitting
        // operations without always needing to bind a block first.
        let start_block = self.base_assembler.new_block();
        self.base_assembler.bind(start_block);
        // We emit the parameters now so that they appear at the beginning of the
        // graph (because the register allocator doesn't like it when Parameters are
        // not in the 1st block). Subsequent calls to `m.Parameter()` will reuse the
        // Parameters created here, thanks to Turboshaft's parameter cache (see
        // AssemblerOpInterface::Parameter).
        let mut i: usize = 0;
        while i < rt::base_after!(self.p(), CallHelper<ReturnType>, DataHolder).call_descriptor().parameter_count() {
            self.parameter(i as i32);
            i += 1;
        }
    }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester<ReturnType> {
    pub base: RawMachineAssemblerTester<i32>,
    pub test_graph_signature: Ptr<CSignature>,
    pub parameter_nodes: [OpIndex; 4],
    pub return_param: OpIndex,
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
    pub unsafe fn parameter(&self, index: usize) -> OpIndex {
        check_gt!(arraysize!(self.parameter_nodes), index, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *self.parameter_nodes.p().cast::<OpIndex>().add(index)
    }
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn construct(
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
        self.m().test_graph_signature = CSignature::make_with_4_params(zone, MachineType::Int32(), p, p_2, p_3, p_4);
        rt::construct_array(self.parameter_nodes.p().cast::<OpIndex>(), rt::len(self.parameter_nodes.p()), |e_1| {
            *e_1.m() = OpIndex::new()
        });
        self.m().return_param = OpIndex::new();
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<OpIndex>().add(i).m() =
                self.load(*p_arr.index_mut(i), RawMachineAssemblerTester::<i32>::parameter(self, i as i32));
            i += 1;
        }
        self.m().return_param = RawMachineAssemblerTester::<i32>::parameter(self, 4);
    }

    /// The BufferedRawMachineAssemblerTester adds a Store node to the IR graph
    /// to store the graph's return value in memory. The memory address for the
    /// Store node is provided as a parameter. By storing the return value in
    /// memory it is possible to return 64 bit values.
    #[inline]
    pub unsafe fn return_(&self, input: OpIndex) {
        if machine_type_for_c_f64().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.store(
                MachineType::PointerRepresentation(),
                self.return_param,
                self.base_assembler.base_reducer_stack.bitcast_tagged_to_word_ptr(V::from_op_index(input)).base,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.store(
                machine_type_for_c_f64().representation(),
                self.return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        rt::base_after!(
            self.base_assembler.p(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
        )
        .return_(self.base_assembler.base_reducer_stack.word32_constant_i32(1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn construct(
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
        self.m().test_graph_signature = CSignature::make_with_4_params(zone, MachineType::Int32(), p, p_2, p_3, p_4);
        rt::construct_array(self.parameter_nodes.p().cast::<OpIndex>(), rt::len(self.parameter_nodes.p()), |e_1| {
            *e_1.m() = OpIndex::new()
        });
        self.m().return_param = OpIndex::new();
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<OpIndex>().add(i).m() =
                self.load(*p_arr.index_mut(i), RawMachineAssemblerTester::<i32>::parameter(self, i as i32));
            i += 1;
        }
        self.m().return_param = RawMachineAssemblerTester::<i32>::parameter(self, 4);
    }

    #[inline]
    pub unsafe fn return_(&self, input: OpIndex) {
        if machine_type_for_c_f32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.store(
                MachineType::PointerRepresentation(),
                self.return_param,
                self.base_assembler.base_reducer_stack.bitcast_tagged_to_word_ptr(V::from_op_index(input)).base,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.store(
                machine_type_for_c_f32().representation(),
                self.return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        rt::base_after!(
            self.base_assembler.p(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
        )
        .return_(self.base_assembler.base_reducer_stack.word32_constant_i32(1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn construct(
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
        self.m().test_graph_signature = CSignature::make_with_4_params(zone, MachineType::Int32(), p, p_2, p_3, p_4);
        rt::construct_array(self.parameter_nodes.p().cast::<OpIndex>(), rt::len(self.parameter_nodes.p()), |e_1| {
            *e_1.m() = OpIndex::new()
        });
        self.m().return_param = OpIndex::new();
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<OpIndex>().add(i).m() =
                self.load(*p_arr.index_mut(i), RawMachineAssemblerTester::<i32>::parameter(self, i as i32));
            i += 1;
        }
        self.m().return_param = RawMachineAssemblerTester::<i32>::parameter(self, 4);
    }

    #[inline]
    pub unsafe fn return_(&self, input: OpIndex) {
        if machine_type_for_c_u32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.store(
                MachineType::PointerRepresentation(),
                self.return_param,
                self.base_assembler.base_reducer_stack.bitcast_tagged_to_word_ptr(V::from_op_index(input)).base,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.store(
                machine_type_for_c_u32().representation(),
                self.return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        rt::base_after!(
            self.base_assembler.p(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
        )
        .return_(self.base_assembler.base_reducer_stack.word32_constant_i32(1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn construct(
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
        self.m().test_graph_signature = CSignature::make_with_4_params(zone, MachineType::Int32(), p, p_2, p_3, p_4);
        rt::construct_array(self.parameter_nodes.p().cast::<OpIndex>(), rt::len(self.parameter_nodes.p()), |e_1| {
            *e_1.m() = OpIndex::new()
        });
        self.m().return_param = OpIndex::new();
        let p_arr = array::<MachineType, 4> { __elems: [p, p_2, p_3, p_4] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *self.parameter_nodes.p().cast::<OpIndex>().add(i).m() =
                self.load(*p_arr.index_mut(i), RawMachineAssemblerTester::<i32>::parameter(self, i as i32));
            i += 1;
        }
        self.m().return_param = RawMachineAssemblerTester::<i32>::parameter(self, 4);
    }

    #[inline]
    pub unsafe fn return_(&self, input: OpIndex) {
        if machine_type_for_c_usize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            self.store(
                MachineType::PointerRepresentation(),
                self.return_param,
                self.base_assembler.base_reducer_stack.bitcast_tagged_to_word_ptr(V::from_op_index(input)).base,
                WriteBarrierKind::NoWriteBarrier,
            );
        } else {
            self.store(
                machine_type_for_c_usize().representation(),
                self.return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        rt::base_after!(
            self.base_assembler.p(),
            AssemblerData,
            AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
        )
        .return_(self.base_assembler.base_reducer_stack.word32_constant_i32(1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: f64, mut p_4: f64) -> f64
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
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: f32, mut p_4: f32) -> f32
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

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: i32, mut p_4: i32) -> u32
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
    pub unsafe fn call<Params0: Copy>(&self, mut p: Params0, mut p_2: Params0, mut p_3: usize, mut p_4: usize) -> usize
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

rt::forward!(BufferedRawMachineAssemblerTester<f64> as Return: return_(&self, input: OpIndex) = Self::return_);
rt::forward!(BufferedRawMachineAssemblerTester<f32> as Return: return_(&self, input: OpIndex) = Self::return_);
rt::forward!(BufferedRawMachineAssemblerTester<u32> as Return: return_(&self, input: OpIndex) = Self::return_);
rt::forward!(BufferedRawMachineAssemblerTester<usize> as Return: return_(&self, input: OpIndex) = Self::return_);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TurboshaftBinop {
    Word32Add,
    Word32Sub,
    Word32Mul,
    Word32BitwiseAnd,
    Word32BitwiseOr,
    Word32BitwiseXor,
    Word64Add,
    Word64Sub,
    Word64Mul,
    Word64BitwiseAnd,
    Word64BitwiseOr,
    Word64BitwiseXor,
}

/// A helper class for integer binary operations. Wraps a machine opcode and
/// provides evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntBinopWrapper<T> {
    pub op: TurboshaftBinop,
    pub _of: PhantomData<T>,
}

impl<T: Copy> IntBinopWrapper<T> {
    #[inline]
    pub unsafe fn new(op: TurboshaftBinop) -> Self { Self { op, _of: PhantomData } }

    #[inline]
    pub unsafe fn make_node(
        self,
        m: Ptr<AssemblerLoadStoreSimplificationReducer_2>,
        a: OpIndex,
        b: OpIndex,
    ) -> OpIndex {
        self.make_node_ptr(m, a, b)
    }

    #[inline]
    pub unsafe fn make_node_ptr(
        self,
        m: Ptr<AssemblerLoadStoreSimplificationReducer_2>,
        a: OpIndex,
        b: OpIndex,
    ) -> OpIndex {
        match self.op {
            TurboshaftBinop::Word32Add => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word32_add(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word32Sub => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word32_sub(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word32Mul => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word32_mul(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word32BitwiseAnd => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word32_bitwise_and(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word32BitwiseOr => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word32_bitwise_or(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word32BitwiseXor => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word32_bitwise_xor(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word64Add => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word64_add(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word64Sub => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word64_sub(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word64Mul => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word64_mul(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word64BitwiseAnd => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word64_bitwise_and(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word64BitwiseOr => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word64_bitwise_or(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
            TurboshaftBinop::Word64BitwiseXor => {
                rt::base_after!(
                    m,
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .word64_bitwise_xor(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b))
                .base
            }
        }
    }
}

impl IntBinopWrapper<u32> {
    #[inline]
    pub unsafe fn eval(self, a: u32, b: u32) -> u32 {
        match self.op {
            TurboshaftBinop::Word32Add | TurboshaftBinop::Word64Add => a.wrapping_add(b),
            TurboshaftBinop::Word32Sub | TurboshaftBinop::Word64Sub => a.wrapping_sub(b),
            TurboshaftBinop::Word32Mul | TurboshaftBinop::Word64Mul => a.wrapping_mul(b),
            TurboshaftBinop::Word32BitwiseAnd | TurboshaftBinop::Word64BitwiseAnd => a & b,
            TurboshaftBinop::Word32BitwiseOr | TurboshaftBinop::Word64BitwiseOr => a | b,
            TurboshaftBinop::Word32BitwiseXor | TurboshaftBinop::Word64BitwiseXor => a ^ b,
        }
    }
}

impl IntBinopWrapper<usize> {
    #[inline]
    pub unsafe fn eval(self, a: usize, b: usize) -> usize {
        match self.op {
            TurboshaftBinop::Word32Add | TurboshaftBinop::Word64Add => a.wrapping_add(b),
            TurboshaftBinop::Word32Sub | TurboshaftBinop::Word64Sub => a.wrapping_sub(b),
            TurboshaftBinop::Word32Mul | TurboshaftBinop::Word64Mul => a.wrapping_mul(b),
            TurboshaftBinop::Word32BitwiseAnd | TurboshaftBinop::Word64BitwiseAnd => a & b,
            TurboshaftBinop::Word32BitwiseOr | TurboshaftBinop::Word64BitwiseOr => a | b,
            TurboshaftBinop::Word32BitwiseXor | TurboshaftBinop::Word64BitwiseXor => a ^ b,
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TurboshaftComparison {
    TaggedEqual,
    Word32Equal,
    Int32LessThan,
    Int32LessThanOrEqual,
    Uint32LessThan,
    Uint32LessThanOrEqual,
    Word64Equal,
    Int64LessThan,
    Int64LessThanOrEqual,
    Uint64LessThan,
    Uint64LessThanOrEqual,
    Float32Equal,
    Float32LessThan,
    Float32LessThanOrEqual,
    Float64Equal,
    Float64LessThan,
    Float64LessThanOrEqual,
}

/// A helper class for testing compares. Wraps a machine opcode and provides
/// evaluation routines and the operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareWrapper {
    pub op: TurboshaftComparison,
}

impl CompareWrapper {
    #[inline]
    pub unsafe fn new(op: TurboshaftComparison) -> Self { Self { op } }

    #[inline]
    pub unsafe fn make_node(
        self,
        m: Ptr<AssemblerLoadStoreSimplificationReducer_2>,
        a: OpIndex,
        b: OpIndex,
    ) -> V<Word32> {
        self.make_node_ptr(m, a, b)
    }

    #[inline]
    pub unsafe fn make_node_ptr(
        self,
        m: Ptr<AssemblerLoadStoreSimplificationReducer_2>,
        a: OpIndex,
        b: OpIndex,
    ) -> V<Word32> {
        match self.op {
            TurboshaftComparison::TaggedEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .tagged_equal(V::from_op_index(a), V::from_op_index(b)),
            TurboshaftComparison::Word32Equal => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .word32_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Int32LessThan => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .int32_less_than(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Int32LessThanOrEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .int32_less_than_or_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Uint32LessThan => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .uint32_less_than(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Uint32LessThanOrEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .uint32_less_than_or_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Word64Equal => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .word64_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Int64LessThan => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .int64_less_than(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Int64LessThanOrEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .int64_less_than_or_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Uint64LessThan => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .uint64_less_than(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Uint64LessThanOrEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .uint64_less_than_or_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Float32Equal => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .float32_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Float32LessThan => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .float32_less_than(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Float32LessThanOrEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .float32_less_than_or_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Float64Equal => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .float64_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Float64LessThan => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .float64_less_than(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
            TurboshaftComparison::Float64LessThanOrEqual => rt::base_after!(
                m,
                AssemblerData,
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
            )
            .float64_less_than_or_equal(ConstOrV::from_op_index(a), ConstOrV::from_op_index(b)),
        }
    }

    #[inline]
    pub unsafe fn int32_compare(self, a: i32, b: i32) -> bool {
        match self.op {
            TurboshaftComparison::Word32Equal | TurboshaftComparison::TaggedEqual => a == b,
            TurboshaftComparison::Int32LessThan => a < b,
            TurboshaftComparison::Int32LessThanOrEqual => a <= b,
            TurboshaftComparison::Uint32LessThan => (a as u32) < b as u32,
            TurboshaftComparison::Uint32LessThanOrEqual => a as u32 <= b as u32,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn int64_compare(self, a: isize, b: isize) -> bool {
        match self.op {
            TurboshaftComparison::Word64Equal | TurboshaftComparison::TaggedEqual => a == b,
            TurboshaftComparison::Int64LessThan => a < b,
            TurboshaftComparison::Int64LessThanOrEqual => a <= b,
            TurboshaftComparison::Uint64LessThan => (a as usize) < b as usize,
            TurboshaftComparison::Uint64LessThanOrEqual => a as usize <= b as usize,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn float32_compare(self, a: f32, b: f32) -> bool {
        match self.op {
            TurboshaftComparison::Float32Equal => a == b,
            TurboshaftComparison::Float32LessThan => a < b,
            TurboshaftComparison::Float32LessThanOrEqual => a <= b,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn float64_compare(self, a: f64, b: f64) -> bool {
        match self.op {
            TurboshaftComparison::Float64Equal => a == b,
            TurboshaftComparison::Float64LessThan => a < b,
            TurboshaftComparison::Float64LessThanOrEqual => a <= b,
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
    pub unsafe fn gen_(&self, m: Ptr<RawMachineAssemblerTester<i32>>, a: OpIndex, b: OpIndex) {
        ((*self.p().cast::<Ptr<BinopGenVtable>>()).gen_)(self.p().raw(), m.raw(), rt::same_bytes(a), rt::same_bytes(b))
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
    pub gen_: unsafe fn(*mut BinopGen, *mut RawMachineAssemblerTester<i32>, u32, u32),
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
                let p0 = m.parameter(0);
                let p1 = m.parameter(1);
                // left = Parameter | Load | Constant
                let n0: OpIndex = if i == -2 {
                    p0
                } else if i == -1 {
                    m.load_from_pointer(self.input_a.p().cast(), MachineType::Int32(), 0)
                } else {
                    m.base_assembler.base_reducer_stack.word32_constant_i32(*inputs.index(i as usize)).base
                };
                // right = Parameter | Load | Constant
                let n1: OpIndex = if j == -2 {
                    p1
                } else if j == -1 {
                    m.load_from_pointer(self.input_b.p().cast(), MachineType::Int32(), 0)
                } else {
                    m.base_assembler.base_reducer_stack.word32_constant_i32(*inputs.index(j as usize)).base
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
