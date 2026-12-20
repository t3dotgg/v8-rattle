// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-codegen-tester.cc, test/unittests/compiler/turboshaft-codegen-tester.h

use crate::builtin_definitions::builtin;
use crate::lib::array::array;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_eq, check_gt_2, unreachable};
use crate::src::base::macros::arraysize;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{NO_SOURCE_POSITION, ZAP_VALUE};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin};
use crate::src::compiler::turboshaft::index::{
    ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, OpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::objects::Object;
use crate::src::objects::union::UnionHeapObject;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, VerifyParams_10, VerifyParams_2, VerifyParams_8, VerifyParams_9, machine_type_for_c_f32,
    machine_type_for_c_f64, machine_type_for_c_i32_i32, machine_type_for_c_u32, machine_type_for_c_usize,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLoadStoreSimplificationReducer_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHolder {
    pub isolate: *mut Isolate,
    pub graph_zone: *mut Zone,
    pub info: *mut OptimizedCompilationInfo,
    /// zone_stats must be destroyed after pipeline_data, so it's declared
    /// before.
    pub zone_stats: ZoneStats,
    pub ts_pipeline_data: PipelineData,
    pub descriptor: *mut CallDescriptor,
}

impl DataHolder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PipelineData::destroy(&raw mut (*this).ts_pipeline_data);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, return_type: MachineType) {
        (*this).isolate = isolate;
        (*this).graph_zone = zone;
        (*this).info = Zone::make_optimized_compilation_info(
            zone,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        PipelineData::construct(
            &raw mut (*this).ts_pipeline_data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            (*this).info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make(zone, return_type) as *const Signature<MachineType>,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        PipelineData::initialize_graph_component(
            &raw mut (*this).ts_pipeline_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn construct_machine_type_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
        p_8: MachineType,
    ) {
        (*this).isolate = isolate;
        (*this).graph_zone = zone;
        (*this).info = Zone::make_optimized_compilation_info(
            zone,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        PipelineData::construct(
            &raw mut (*this).ts_pipeline_data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            (*this).info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_machine_type_machine_type_machine_type_5(zone, return_type, p, p_5, p_6, p_7, p_8)
                as *const Signature<MachineType>,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        PipelineData::initialize_graph_component(
            &raw mut (*this).ts_pipeline_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn construct_machine_type_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
    ) {
        (*this).isolate = isolate;
        (*this).graph_zone = zone;
        (*this).info = Zone::make_optimized_compilation_info(
            zone,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        PipelineData::construct(
            &raw mut (*this).ts_pipeline_data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            (*this).info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_machine_type_zone(zone, return_type, p, p_5, p_6, p_7) as *const Signature<MachineType>,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        PipelineData::initialize_graph_component(
            &raw mut (*this).ts_pipeline_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        (*this).isolate = isolate;
        (*this).graph_zone = zone;
        (*this).info = Zone::make_optimized_compilation_info(
            zone,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        PipelineData::construct(
            &raw mut (*this).ts_pipeline_data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            (*this).info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_machine_type_machine_type(zone, return_type, p, p_5, p_6) as *const Signature<MachineType>,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        PipelineData::initialize_graph_component(
            &raw mut (*this).ts_pipeline_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn construct_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
    ) {
        (*this).isolate = isolate;
        (*this).graph_zone = zone;
        (*this).info = Zone::make_optimized_compilation_info(
            zone,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        PipelineData::construct(
            &raw mut (*this).ts_pipeline_data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            (*this).info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_zone(zone, return_type, p, p_5) as *const Signature<MachineType>,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        PipelineData::initialize_graph_component(
            &raw mut (*this).ts_pipeline_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn construct_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
    ) {
        (*this).isolate = isolate;
        (*this).graph_zone = zone;
        (*this).info = Zone::make_optimized_compilation_info(
            zone,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        PipelineData::construct(
            &raw mut (*this).ts_pipeline_data,
            &raw mut (*this).zone_stats,
            TurboshaftPipelineKind::JS,
            isolate,
            (*this).info,
            &AssemblerOptions::default(isolate),
            NO_SOURCE_POSITION,
        );
        (*this).descriptor = Linkage::get_simplified_c_descriptor(
            zone,
            CSignature::make_machine_type(zone, return_type, p) as *const Signature<MachineType>,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        PipelineData::initialize_graph_component(
            &raw mut (*this).ts_pipeline_data,
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ts_pipeline_data(this: *mut Self) -> *mut PipelineData { &raw mut (*this).ts_pipeline_data }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).graph_zone }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut Graph { PipelineData::graph(&raw const (*this).ts_pipeline_data) }

    #[inline]
    pub unsafe fn call_descriptor(this: *mut Self) -> *mut CallDescriptor { (*this).descriptor }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTesterVtable<ReturnType> {
    pub base_call_helper: CallHelper<ReturnType>,
    pub base_data_holder: DataHolder,
    pub base_assembler: AssemblerLoadStoreSimplificationReducer_2,
    pub kind: CodeKind,
    pub code: MaybeHandle<Code>,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl RawMachineAssemblerTesterVtable<i32> {
    #[inline]
    pub unsafe fn construct_zone(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make(zone, machine_type_for_c_i32_i32()) as *mut Signature<MachineType>,
        );
        DataHolder::construct(&raw mut (*this).base_data_holder, isolate, zone, machine_type_for_c_i32_i32());
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        AssemblerLoadStoreSimplificationReducer_2::construct(
            &raw mut (*this).base_assembler,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::zone(&raw mut (*this).base_data_holder),
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
    ) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type_machine_type_machine_type_5(
                zone,
                machine_type_for_c_i32_i32(),
                p,
                p_4,
                p_5,
                p_6,
                p_7,
            ) as *mut Signature<MachineType>,
        );
        DataHolder::construct_machine_type_isolate(
            &raw mut (*this).base_data_holder,
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
            p_4,
            p_5,
            p_6,
            p_7,
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        AssemblerLoadStoreSimplificationReducer_2::construct(
            &raw mut (*this).base_assembler,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::zone(&raw mut (*this).base_data_holder),
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_i32(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type_machine_type(zone, machine_type_for_c_i32_i32(), p, p_4, p_5)
                as *mut Signature<MachineType>,
        );
        DataHolder::construct_isolate(
            &raw mut (*this).base_data_holder,
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
            p_4,
            p_5,
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        AssemblerLoadStoreSimplificationReducer_2::construct(
            &raw mut (*this).base_assembler,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::zone(&raw mut (*this).base_data_holder),
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType, p_4: MachineType) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_zone(zone, machine_type_for_c_i32_i32(), p, p_4) as *mut Signature<MachineType>,
        );
        DataHolder::construct_zone(
            &raw mut (*this).base_data_holder,
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
            p_4,
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        AssemblerLoadStoreSimplificationReducer_2::construct(
            &raw mut (*this).base_assembler,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::zone(&raw mut (*this).base_data_holder),
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_isolate(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<i32>::construct(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::make_machine_type(zone, machine_type_for_c_i32_i32(), p) as *mut Signature<MachineType>,
        );
        DataHolder::construct_machine_type(
            &raw mut (*this).base_data_holder,
            isolate,
            zone,
            machine_type_for_c_i32_i32(),
            p,
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        AssemblerLoadStoreSimplificationReducer_2::construct(
            &raw mut (*this).base_assembler,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::zone(&raw mut (*this).base_data_holder),
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AssemblerLoadStoreSimplificationReducer_2::destroy(&raw mut (*this).base_assembler);
        DataHolder::destroy(&raw mut (*this).base_data_holder);
        CallHelper::<i32>::destroy(this as *mut CallHelper<i32>);
    }

    #[inline]
    pub unsafe fn pointer_constant(this: *mut Self, value: *mut rt::c_void) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int_ptr_constant(&raw mut (*this).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, value as usize as isize).base
    }

    #[inline]
    pub unsafe fn load_from_pointer(
        this: *mut Self,
        address: *mut rt::c_void,
        type_: MachineType,
        offset: i32,
    ) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::load(
            &raw mut (*this).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >,
            Self::pointer_constant(this, address),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::from_machine_type(type_),
            offset,
        )
    }

    #[inline]
    pub unsafe fn load(this: *mut Self, type_: MachineType, base: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::from_machine_type(type_);
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::load(
            &raw mut (*this).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >,
            base,
            LoadOpKind::raw_aligned(),
            mem_rep,
            0,
        )
    }

    #[inline]
    pub unsafe fn store_to_pointer(
        this: *mut Self,
        address: *mut rt::c_void,
        rep: MachineRepresentation,
        value: OpIndex,
    ) {
        // Otherwise, we can use an offset instead of an Index.
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::store(
            &raw mut (*this).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >,
            Self::pointer_constant(this, address),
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
        this: *mut Self,
        rep: MachineRepresentation,
        base: OpIndex,
        value: OpIndex,
        write_barrier: WriteBarrierKind,
    ) {
        let mem_rep = MemoryRepresentation::from_machine_representation(rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::store(
            &raw mut (*this).base_assembler.base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >,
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
    pub unsafe fn int32_greater_than(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int32_less_than(&raw mut (*this).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(b), ConstOrVWord32::from_v(a))
    }

    #[inline]
    pub unsafe fn uint32_greater_than_or_equal(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::uint32_less_than_or_equal(&raw mut (*this).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(b), ConstOrVWord32::from_v(a))
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        if (*this).code.base.is_null() {
            (*this).code = Pipeline::generate_turboshaft_code_for_testing(
                DataHolder::call_descriptor(&raw mut (*this).base_data_holder),
                DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            );
        }
        Code::instruction_start((*this).code.to_handle_checked().arrow().arrow())
    }
}

impl RawMachineAssemblerTesterVtable<u32> {
    #[inline]
    pub unsafe fn construct_machine_type(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        CallHelper::<u32>::construct(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::make_machine_type_zone(zone, machine_type_for_c_u32(), p, p_4, p_5, p_6)
                as *mut Signature<MachineType>,
        );
        DataHolder::construct_machine_type_zone(
            &raw mut (*this).base_data_holder,
            isolate,
            zone,
            machine_type_for_c_u32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE.0.0.slots as *const rt::Table;
        AssemblerLoadStoreSimplificationReducer_2::construct(
            &raw mut (*this).base_assembler,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::graph(&raw mut (*this).base_data_holder),
            DataHolder::zone(&raw mut (*this).base_data_holder),
        );
        (*this).base_call_helper.vptr =
            &raw const RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = CodeKind::FOR_TESTING;
        (*this).code = MaybeHandle::<Code>::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AssemblerLoadStoreSimplificationReducer_2::destroy(&raw mut (*this).base_assembler);
        DataHolder::destroy(&raw mut (*this).base_data_holder);
        CallHelper::<u32>::destroy(this as *mut CallHelper<u32>);
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        if (*this).code.base.is_null() {
            (*this).code = Pipeline::generate_turboshaft_code_for_testing(
                DataHolder::call_descriptor(&raw mut (*this).base_data_holder),
                DataHolder::ts_pipeline_data(&raw mut (*this).base_data_holder),
            );
        }
        Code::instruction_start((*this).code.to_handle_checked().arrow().arrow())
    }
}

impl<ReturnType: Copy> RawMachineAssemblerTesterVtable<ReturnType> {
    #[inline]
    pub unsafe fn parameter(this: *mut Self, i: i32) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::parameter_register_representation(&raw mut (*this).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, i, RegisterRepresentation::from_machine_type(CallDescriptor::get_parameter_type(DataHolder::call_descriptor(&raw mut (*this).base_data_holder), i as usize)), std::ptr::null::<i8>())
    }

    #[inline]
    pub unsafe fn int32_greater_than_or_equal(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::int32_less_than_or_equal(&raw mut (*this).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(b), ConstOrVWord32::from_v(a))
    }

    #[inline]
    pub unsafe fn uint32_greater_than(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::uint32_less_than(&raw mut (*this).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord32::from_v(b), ConstOrVWord32::from_v(a))
    }

    #[inline]
    pub unsafe fn init(this: *mut Self) {
        // We bind a block right at the start so that the test can start emitting
        // operations without always needing to bind a block first.
        let start_block = AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*this).base_assembler);
        AssemblerLoadStoreSimplificationReducer_2::bind(&raw mut (*this).base_assembler, start_block);
        // We emit the parameters now so that they appear at the beginning of the
        // graph (because the register allocator doesn't like it when Parameters are
        // not in the 1st block). Subsequent calls to `m.Parameter()` will reuse the
        // Parameters created here, thanks to Turboshaft's parameter cache (see
        // AssemblerOpInterface::Parameter).
        let mut i: usize = 0;
        while i < CallDescriptor::parameter_count(DataHolder::call_descriptor(&raw mut (*this).base_data_holder)) {
            Self::parameter(this, i as i32);
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTesterVtable_2<ReturnType> {
    pub destroy: unsafe fn(*mut RawMachineAssemblerTesterVtable<ReturnType>),
    pub delete: unsafe fn(*mut RawMachineAssemblerTesterVtable<ReturnType>),
    pub generate: unsafe fn(*mut RawMachineAssemblerTesterVtable<ReturnType>) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for RawMachineAssemblerTesterVtable<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTesterVtable<i32>) {
        RawMachineAssemblerTesterVtable::<i32>::destroy(this)
    }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_I32_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable_2::<i32> {
            destroy: RawMachineAssemblerTesterVtable::<i32>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTesterVtable::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTesterVtable::<i32>::generate,
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for RawMachineAssemblerTesterVtable<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTesterVtable<u32>) {
        RawMachineAssemblerTesterVtable::<u32>::destroy(this)
    }
}

pub static RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE: rt::Const<(rt::VTable<RawMachineAssemblerTesterVtable_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RawMachineAssemblerTesterVtable_2::<u32> {
            destroy: RawMachineAssemblerTesterVtable::<u32>::destroy,
            delete: |p0| unsafe {
                RawMachineAssemblerTesterVtable::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: RawMachineAssemblerTesterVtable::<u32>::generate,
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester<ReturnType> {
    pub base: RawMachineAssemblerTesterVtable<i32>,
    pub test_graph_signature: *mut CSignature,
    pub parameter_nodes: [OpIndex; 4],
    pub return_param: OpIndex,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTesterVtable::<i32>::destroy(this as *mut RawMachineAssemblerTesterVtable<i32>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type(
            this as *mut RawMachineAssemblerTesterVtable<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr =
            &raw const BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature = CSignature::make_machine_type_zone(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param = OpIndex::new();
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut OpIndex).add(i) = RawMachineAssemblerTesterVtable::<i32>::load(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                *array::<MachineType, 4>::index(&raw mut p_arr, i),
                RawMachineAssemblerTesterVtable::<i32>::parameter(
                    this as *mut RawMachineAssemblerTesterVtable<i32>,
                    i as i32,
                ),
            );
            i += 1;
        }
        (*this).return_param =
            RawMachineAssemblerTesterVtable::<i32>::parameter(this as *mut RawMachineAssemblerTesterVtable<i32>, 4);
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTesterVtable::<i32>::generate(this as *mut RawMachineAssemblerTesterVtable<i32>)
    }

    /// The BufferedRawMachineAssemblerTester adds a Store node to the IR graph
    /// to store the graph's return value in memory. The memory address for the
    /// Store node is provided as a parameter. By storing the return value in
    /// memory it is possible to return 64 bit values.
    #[inline]
    pub unsafe fn return_(this: *mut Self, input: OpIndex) {
        if machine_type_for_c_f64().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTesterVtable::<i32>::store(this as *mut RawMachineAssemblerTesterVtable<i32>, MachineType::PointerRepresentation(), (*this).return_param, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<Object>::from_op_index(input)).base, WriteBarrierKind::NoWriteBarrier);
        } else {
            RawMachineAssemblerTesterVtable::<i32>::store(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                machine_type_for_c_f64().representation(),
                (*this).return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTesterVtable::<i32>::destroy(this as *mut RawMachineAssemblerTesterVtable<i32>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type(
            this as *mut RawMachineAssemblerTesterVtable<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr =
            &raw const BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_F32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature = CSignature::make_machine_type_zone(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param = OpIndex::new();
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut OpIndex).add(i) = RawMachineAssemblerTesterVtable::<i32>::load(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                *array::<MachineType, 4>::index(&raw mut p_arr, i),
                RawMachineAssemblerTesterVtable::<i32>::parameter(
                    this as *mut RawMachineAssemblerTesterVtable<i32>,
                    i as i32,
                ),
            );
            i += 1;
        }
        (*this).return_param =
            RawMachineAssemblerTesterVtable::<i32>::parameter(this as *mut RawMachineAssemblerTesterVtable<i32>, 4);
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTesterVtable::<i32>::generate(this as *mut RawMachineAssemblerTesterVtable<i32>)
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, input: OpIndex) {
        if machine_type_for_c_f32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTesterVtable::<i32>::store(this as *mut RawMachineAssemblerTesterVtable<i32>, MachineType::PointerRepresentation(), (*this).return_param, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<Object>::from_op_index(input)).base, WriteBarrierKind::NoWriteBarrier);
        } else {
            RawMachineAssemblerTesterVtable::<i32>::store(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                machine_type_for_c_f32().representation(),
                (*this).return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTesterVtable::<i32>::destroy(this as *mut RawMachineAssemblerTesterVtable<i32>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type(
            this as *mut RawMachineAssemblerTesterVtable<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr =
            &raw const BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_U32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature = CSignature::make_machine_type_zone(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param = OpIndex::new();
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut OpIndex).add(i) = RawMachineAssemblerTesterVtable::<i32>::load(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                *array::<MachineType, 4>::index(&raw mut p_arr, i),
                RawMachineAssemblerTesterVtable::<i32>::parameter(
                    this as *mut RawMachineAssemblerTesterVtable<i32>,
                    i as i32,
                ),
            );
            i += 1;
        }
        (*this).return_param =
            RawMachineAssemblerTesterVtable::<i32>::parameter(this as *mut RawMachineAssemblerTesterVtable<i32>, 4);
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTesterVtable::<i32>::generate(this as *mut RawMachineAssemblerTesterVtable<i32>)
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, input: OpIndex) {
        if machine_type_for_c_u32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTesterVtable::<i32>::store(this as *mut RawMachineAssemblerTesterVtable<i32>, MachineType::PointerRepresentation(), (*this).return_param, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<Object>::from_op_index(input)).base, WriteBarrierKind::NoWriteBarrier);
        } else {
            RawMachineAssemblerTesterVtable::<i32>::store(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                machine_type_for_c_u32().representation(),
                (*this).return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1234).base);
    }
}

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RawMachineAssemblerTesterVtable::<i32>::destroy(this as *mut RawMachineAssemblerTesterVtable<i32>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type(
            this as *mut RawMachineAssemblerTesterVtable<i32>,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_call_helper.vptr =
            &raw const BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_USIZE_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature = CSignature::make_machine_type_zone(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param = OpIndex::new();
        let mut p_arr = array::<MachineType, 4> { __elems: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.size() {
            *(&raw mut (*this).parameter_nodes as *mut OpIndex).add(i) = RawMachineAssemblerTesterVtable::<i32>::load(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                *array::<MachineType, 4>::index(&raw mut p_arr, i),
                RawMachineAssemblerTesterVtable::<i32>::parameter(
                    this as *mut RawMachineAssemblerTesterVtable<i32>,
                    i as i32,
                ),
            );
            i += 1;
        }
        (*this).return_param =
            RawMachineAssemblerTesterVtable::<i32>::parameter(this as *mut RawMachineAssemblerTesterVtable<i32>, 4);
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        RawMachineAssemblerTesterVtable::<i32>::generate(this as *mut RawMachineAssemblerTesterVtable<i32>)
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, input: OpIndex) {
        if machine_type_for_c_usize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTesterVtable::<i32>::store(this as *mut RawMachineAssemblerTesterVtable<i32>, MachineType::PointerRepresentation(), (*this).return_param, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, V::<Object>::from_op_index(input)).base, WriteBarrierKind::NoWriteBarrier);
        } else {
            RawMachineAssemblerTesterVtable::<i32>::store(
                this as *mut RawMachineAssemblerTesterVtable<i32>,
                machine_type_for_c_usize().representation(),
                (*this).return_param,
                input,
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::return_(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*this).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 1234).base);
    }
}

impl<ReturnType: Copy> BufferedRawMachineAssemblerTester<ReturnType> {
    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn parameter(this: *mut Self, index: usize) -> OpIndex {
        check_gt_2!(arraysize!((*this).parameter_nodes), index, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *(&raw mut (*this).parameter_nodes as *mut OpIndex).add(index)
    }
}

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: f64,
        mut p_4: f64,
    ) -> f64
    where
        CSignature: VerifyParams_8<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f64;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        <CSignature as VerifyParams_8<Params0>>::verify_params(
            (*this).test_graph_signature as *mut Signature<MachineType>,
        );
        CallHelper::<i32>::call_void_ptr_void_ptr(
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
    pub unsafe fn call<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: f32,
        mut p_4: f32,
    ) -> f32
    where
        CSignature: VerifyParams_9<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value = 0.0f32;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        <CSignature as VerifyParams_9<Params0>>::verify_params(
            (*this).test_graph_signature as *mut Signature<MachineType>,
        );
        CallHelper::<i32>::call_void_ptr_void_ptr(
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

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn call<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: i32,
        mut p_4: i32,
    ) -> u32
    where
        CSignature: VerifyParams_10<Params0>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: u32 = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        <CSignature as VerifyParams_10<Params0>>::verify_params(
            (*this).test_graph_signature as *mut Signature<MachineType>,
        );
        CallHelper::<i32>::call_void_ptr_void_ptr(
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
    pub unsafe fn call<Params0: Copy>(
        this: *mut Self,
        mut p: Params0,
        mut p_2: Params0,
        mut p_3: usize,
        mut p_4: usize,
    ) -> usize
    where
        CSignature: VerifyParams_2<Params0, usize, usize>,
    {
        let mut zap_data: [usize; 2] = [ZAP_VALUE, ZAP_VALUE];
        let mut return_value: usize = 0;
        mem_copy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        <CSignature as VerifyParams_2<Params0, usize, usize>>::verify_params(
            (*this).test_graph_signature as *mut Signature<MachineType>,
        );
        CallHelper::<i32>::call_void_ptr_void_ptr(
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
pub struct BufferedRawMachineAssemblerTester_2<ReturnType> {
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
    rt::VTable<BufferedRawMachineAssemblerTester_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_2::<f64> {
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
    rt::VTable<BufferedRawMachineAssemblerTester_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_2::<f32> {
        destroy: BufferedRawMachineAssemblerTester::<f32>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<f32>::generate,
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
    rt::VTable<BufferedRawMachineAssemblerTester_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_2::<u32> {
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
    rt::VTable<BufferedRawMachineAssemblerTester_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_2::<usize> {
        destroy: BufferedRawMachineAssemblerTester::<usize>::destroy,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: BufferedRawMachineAssemblerTester::<usize>::generate,
        _of: std::marker::PhantomData,
    },
},));

pub trait Return: Sized {
    unsafe fn return_(this: *mut Self, input: OpIndex);
}

impl Return for BufferedRawMachineAssemblerTester<f64> {
    #[inline(always)]
    unsafe fn return_(this: *mut Self, input: OpIndex) {
        BufferedRawMachineAssemblerTester::<f64>::return_(this, input)
    }
}

impl Return for BufferedRawMachineAssemblerTester<f32> {
    #[inline(always)]
    unsafe fn return_(this: *mut Self, input: OpIndex) {
        BufferedRawMachineAssemblerTester::<f32>::return_(this, input)
    }
}

impl Return for BufferedRawMachineAssemblerTester<u32> {
    #[inline(always)]
    unsafe fn return_(this: *mut Self, input: OpIndex) {
        BufferedRawMachineAssemblerTester::<u32>::return_(this, input)
    }
}

impl Return for BufferedRawMachineAssemblerTester<usize> {
    #[inline(always)]
    unsafe fn return_(this: *mut Self, input: OpIndex) {
        BufferedRawMachineAssemblerTester::<usize>::return_(this, input)
    }
}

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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> IntBinopWrapper<T> {
    #[inline]
    pub unsafe fn new(op: TurboshaftBinop) -> Self { Self { op, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn make_node(
        self,
        m: *mut AssemblerLoadStoreSimplificationReducer_2,
        a: OpIndex,
        b: OpIndex,
    ) -> OpIndex {
        self.make_node_ptr(m, a, b)
    }

    #[inline]
    pub unsafe fn make_node_ptr(
        self,
        m: *mut AssemblerLoadStoreSimplificationReducer_2,
        a: OpIndex,
        b: OpIndex,
    ) -> OpIndex {
        match self.op {
            TurboshaftBinop::Word32Add => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word32Sub => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_sub(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word32Mul => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_mul(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word32BitwiseAnd => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_bitwise_and(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word32BitwiseOr => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_bitwise_or(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word32BitwiseXor => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_bitwise_xor(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word64Add => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word64Sub => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_sub(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word64Mul => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_mul(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word64BitwiseAnd => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_bitwise_and(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word64BitwiseOr => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_bitwise_or(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            )
            .base,
            TurboshaftBinop::Word64BitwiseXor => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_bitwise_xor(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            )
            .base,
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
        m: *mut AssemblerLoadStoreSimplificationReducer_2,
        a: OpIndex,
        b: OpIndex,
    ) -> V<WordWithBits<32>> {
        self.make_node_ptr(m, a, b)
    }

    #[inline]
    pub unsafe fn make_node_ptr(
        self,
        m: *mut AssemblerLoadStoreSimplificationReducer_2,
        a: OpIndex,
        b: OpIndex,
    ) -> V<WordWithBits<32>> {
        match self.op {
            TurboshaftComparison::TaggedEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::tagged_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                V::<UnionHeapObject>::from_op_index(a),
                V::<UnionHeapObject>::from_op_index(b),
            ),
            TurboshaftComparison::Word32Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            ),
            TurboshaftComparison::Int32LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int32_less_than(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            ),
            TurboshaftComparison::Int32LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int32_less_than_or_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            ),
            TurboshaftComparison::Uint32LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint32_less_than(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            ),
            TurboshaftComparison::Uint32LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint32_less_than_or_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(a),
                ConstOrVWord32::from_op_index(b),
            ),
            TurboshaftComparison::Word64Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            ),
            TurboshaftComparison::Int64LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int64_less_than(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            ),
            TurboshaftComparison::Int64LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int64_less_than_or_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            ),
            TurboshaftComparison::Uint64LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint64_less_than(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            ),
            TurboshaftComparison::Uint64LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::uint64_less_than_or_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(a),
                ConstOrVWord64::from_op_index(b),
            ),
            TurboshaftComparison::Float32Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(a),
                ConstOrVFloat32::from_op_index(b),
            ),
            TurboshaftComparison::Float32LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_less_than(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(a),
                ConstOrVFloat32::from_op_index(b),
            ),
            TurboshaftComparison::Float32LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_less_than_or_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(a),
                ConstOrVFloat32::from_op_index(b),
            ),
            TurboshaftComparison::Float64Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(a),
                ConstOrVFloat64::from_op_index(b),
            ),
            TurboshaftComparison::Float64LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_less_than(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(a),
                ConstOrVFloat64::from_op_index(b),
            ),
            TurboshaftComparison::Float64LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_less_than_or_equal(
                &raw mut (*m).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(a),
                ConstOrVFloat64::from_op_index(b),
            ),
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
    pub vptr: *const rt::Table,
}

impl BinopGen {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BINOP_GEN_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGenVtable {
    pub gen_: unsafe fn(*mut BinopGen, *mut RawMachineAssemblerTesterVtable<i32>, u32, u32),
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
                    m = RawMachineAssemblerTesterVtable::<i32>::construct(
                        (*this).isolate,
                        (*this).zone,
                        MachineType::Int32(),
                        MachineType::Int32()
                    )
                );
                let p0 = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 0);
                let p1 = RawMachineAssemblerTesterVtable::<i32>::parameter(m, 1);
                // left = Parameter | Load | Constant
                let n0: OpIndex = if i == -2 {
                    p0
                } else if i == -1 {
                    RawMachineAssemblerTesterVtable::<i32>::load_from_pointer(
                        m,
                        &raw mut (*this).input_a as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, *inputs.index(i as usize)).base
                };
                // right = Parameter | Load | Constant
                let n1: OpIndex = if j == -2 {
                    p1
                } else if j == -1 {
                    RawMachineAssemblerTesterVtable::<i32>::load_from_pointer(
                        m,
                        &raw mut (*this).input_b as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*m).base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, *inputs.index(j as usize)).base
                };
                ((**((*this).gen_ as *const *const BinopGenVtable)).gen_)(
                    (*this).gen_,
                    m,
                    rt::same_bytes(n0),
                    rt::same_bytes(n1),
                );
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

    pub unsafe fn run(this: *mut Self, m: *mut RawMachineAssemblerTesterVtable<i32>) {
        let range = ValueHelper::int32_vector();
        for pl in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for pr in rt::values(range_2.begin(), range_2.end()) {
                (*this).input_a = pl;
                (*this).input_b = pr;
                let expect: i32 = ((**((*this).gen_ as *const *const BinopGenVtable)).expected)(
                    (*this).gen_,
                    (*this).input_a,
                    (*this).input_b,
                );
                check_eq!(
                    expect,
                    CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                    c"expect == m->Call(input_a, input_b)"
                );
            }
        }
    }

    pub unsafe fn run_left(this: *mut Self, m: *mut RawMachineAssemblerTesterVtable<i32>) {
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            (*this).input_a = i as i32;
            let expect: i32 = ((**((*this).gen_ as *const *const BinopGenVtable)).expected)(
                (*this).gen_,
                (*this).input_a,
                (*this).input_b,
            );
            check_eq!(
                expect,
                CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                c"expect == m->Call(input_a, input_b)"
            );
        }
    }

    pub unsafe fn run_right(this: *mut Self, m: *mut RawMachineAssemblerTesterVtable<i32>) {
        let range = ValueHelper::uint32_vector();
        for i in rt::values(range.begin(), range.end()) {
            (*this).input_b = i as i32;
            let expect: i32 = ((**((*this).gen_ as *const *const BinopGenVtable)).expected)(
                (*this).gen_,
                (*this).input_a,
                (*this).input_b,
            );
            check_eq!(
                expect,
                CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                c"expect == m->Call(input_a, input_b)"
            );
        }
    }
}
