// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-codegen-tester.cc, test/unittests/compiler/turboshaft-codegen-tester.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpGTImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{kNoSourcePosition, kZapValue};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_379c, ReducerBase};
use crate::src::compiler::turboshaft::graph::{Graph, graph_origin};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::LoadOp_Kind;
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::objects::Object;
use crate::src::objects::union::MaybeObject;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, MachineTypeForC_f32, MachineTypeForC_f64, MachineTypeForC_i32, MachineTypeForC_u32,
    MachineTypeForC_usize,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_LoadStoreSimplificationReducer;

impl Int32BinopInputShapeTester {
    pub unsafe fn TestAllInputShapes(this: *mut Self) {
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
                rt::local!(m, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
                    m,
                    (*this).isolate_,
                    (*this).zone_,
                    MachineType::Int32(),
                    MachineType::Int32(),
                );
                let _m = rt::guard(m);
                let p0 = RawMachineAssemblerTester_i32::Parameter(m, 0);
                let p1 = RawMachineAssemblerTester_i32::Parameter(m, 1);
                // left = Parameter | Load | Constant
                let n0: OpIndex = if i == -2 {
                    p0
                } else if i == -1 {
                    RawMachineAssemblerTester_i32::LoadFromPointer(
                        m,
                        &raw mut (*this).input_a as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        *inputs.op_index(i as usize),
                    )
                    .base
                };
                // right = Parameter | Load | Constant
                let n1: OpIndex = if j == -2 {
                    p1
                } else if j == -1 {
                    RawMachineAssemblerTester_i32::LoadFromPointer(
                        m,
                        &raw mut (*this).input_b as *mut rt::c_void,
                        MachineType::Int32(),
                        0,
                    )
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                        &raw mut (*m)
                            .base_Assembler_LoadStoreSimplificationReducer
                            .base_LoadStoreSimplificationReducer_f9ee
                            .base
                            .base
                            .base,
                        *inputs.op_index(j as usize),
                    )
                    .base
                };
                ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).gen_)(
                    (*this).gen_,
                    m,
                    rt::same_bytes(n0),
                    rt::same_bytes(n1),
                );
                if i >= 0 {
                    (*this).input_a = *inputs.op_index(i as usize);
                    Self::RunRight(this, m);
                } else if j >= 0 {
                    (*this).input_b = *inputs.op_index(j as usize);
                    Self::RunLeft(this, m);
                } else {
                    Self::Run(this, m);
                }
            }
        }
    }

    pub unsafe fn Run(this: *mut Self, m: *mut RawMachineAssemblerTester_i32) {
        let range_1 = ValueHelper::int32_vector();
        for pl in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for pr in rt::values(range_2.begin(), range_2.end()) {
                (*this).input_a = pl;
                (*this).input_b = pr;
                let expect: i32 = ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).expected)(
                    (*this).gen_,
                    (*this).input_a,
                    (*this).input_b,
                );
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    expect,
                    CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
                );
                rt::check!(_cmp, V8_Fatal, c"expect == m->Call(input_a, input_b)");
            }
        }
    }

    pub unsafe fn RunLeft(this: *mut Self, m: *mut RawMachineAssemblerTester_i32) {
        let range_1 = ValueHelper::uint32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            (*this).input_a = i as i32;
            let expect: i32 = ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).expected)(
                (*this).gen_,
                (*this).input_a,
                (*this).input_b,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expect,
                CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
            );
            rt::check!(_cmp, V8_Fatal, c"expect == m->Call(input_a, input_b)");
        }
    }

    pub unsafe fn RunRight(this: *mut Self, m: *mut RawMachineAssemblerTester_i32) {
        let range_1 = ValueHelper::uint32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            (*this).input_b = i as i32;
            let expect: i32 = ((**((*this).gen_ as *const *const BinopGen_i32_vtable)).expected)(
                (*this).gen_,
                (*this).input_a,
                (*this).input_b,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expect,
                CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, (*this).input_a, (*this).input_b),
            );
            rt::check!(_cmp, V8_Fatal, c"expect == m->Call(input_a, input_b)");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHolder {
    pub isolate_: *mut Isolate,
    pub graph_zone_: *mut Zone,
    pub info_: *mut OptimizedCompilationInfo,
    /// zone_stats_ must be destroyed after pipeline_data_, so it's declared
    /// before.
    pub zone_stats_: ZoneStats,
    pub ts_pipeline_data_: PipelineData,
    pub descriptor_: *mut CallDescriptor,
}

impl DataHolder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PipelineData::dtor(&raw mut (*this).ts_pipeline_data_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, return_type: MachineType) {
        (*this).isolate_ = isolate;
        (*this).graph_zone_ = zone;
        (*this).info_ = Zone::New_OptimizedCompilationInfo(
            zone,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        PipelineData::ctor(
            &raw mut (*this).ts_pipeline_data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kJS,
            isolate,
            (*this).info_,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).descriptor_ = Linkage::GetSimplifiedCDescriptor(
            zone,
            CSignature::New(zone, return_type) as *const Signature<MachineType>,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).ts_pipeline_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ctor_MachineType_99cd(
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
        (*this).isolate_ = isolate;
        (*this).graph_zone_ = zone;
        (*this).info_ = Zone::New_OptimizedCompilationInfo(
            zone,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        PipelineData::ctor(
            &raw mut (*this).ts_pipeline_data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kJS,
            isolate,
            (*this).info_,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).descriptor_ = Linkage::GetSimplifiedCDescriptor(
            zone,
            CSignature::New_MachineType_d3fb(zone, return_type, p, p_5, p_6, p_7, p_8) as *const Signature<MachineType>,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).ts_pipeline_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ctor_MachineType_15e2(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
    ) {
        (*this).isolate_ = isolate;
        (*this).graph_zone_ = zone;
        (*this).info_ = Zone::New_OptimizedCompilationInfo(
            zone,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        PipelineData::ctor(
            &raw mut (*this).ts_pipeline_data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kJS,
            isolate,
            (*this).info_,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).descriptor_ = Linkage::GetSimplifiedCDescriptor(
            zone,
            CSignature::New_MachineType_0b6e(zone, return_type, p, p_5, p_6, p_7) as *const Signature<MachineType>,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).ts_pipeline_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ctor_MachineType_97eb(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        (*this).isolate_ = isolate;
        (*this).graph_zone_ = zone;
        (*this).info_ = Zone::New_OptimizedCompilationInfo(
            zone,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        PipelineData::ctor(
            &raw mut (*this).ts_pipeline_data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kJS,
            isolate,
            (*this).info_,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).descriptor_ = Linkage::GetSimplifiedCDescriptor(
            zone,
            CSignature::New_MachineType_26aa(zone, return_type, p, p_5, p_6) as *const Signature<MachineType>,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).ts_pipeline_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
        p_5: MachineType,
    ) {
        (*this).isolate_ = isolate;
        (*this).graph_zone_ = zone;
        (*this).info_ = Zone::New_OptimizedCompilationInfo(
            zone,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        PipelineData::ctor(
            &raw mut (*this).ts_pipeline_data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kJS,
            isolate,
            (*this).info_,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).descriptor_ = Linkage::GetSimplifiedCDescriptor(
            zone,
            CSignature::New_MachineType_MachineType(zone, return_type, p, p_5) as *const Signature<MachineType>,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).ts_pipeline_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ctor_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        return_type: MachineType,
        p: MachineType,
    ) {
        (*this).isolate_ = isolate;
        (*this).graph_zone_ = zone;
        (*this).info_ = Zone::New_OptimizedCompilationInfo(
            zone,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            zone,
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        PipelineData::ctor(
            &raw mut (*this).ts_pipeline_data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kJS,
            isolate,
            (*this).info_,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).descriptor_ = Linkage::GetSimplifiedCDescriptor(
            zone,
            CSignature::New_MachineType(zone, return_type, p) as *const Signature<MachineType>,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).ts_pipeline_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn ts_pipeline_data(this: *mut Self) -> *mut PipelineData { &raw mut (*this).ts_pipeline_data_ }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).graph_zone_ }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut Graph { PipelineData::graph(&raw const (*this).ts_pipeline_data_) }

    #[inline]
    pub unsafe fn call_descriptor(this: *mut Self) -> *mut CallDescriptor { (*this).descriptor_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_i32 {
    pub base_CallHelper_i32: CallHelper<i32>,
    pub base_DataHolder: DataHolder,
    pub base_Assembler_LoadStoreSimplificationReducer: Assembler_LoadStoreSimplificationReducer,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_vtable<ReturnType, T> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub Generate: unsafe fn(*mut T) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for RawMachineAssemblerTester_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_i32) { RawMachineAssemblerTester_i32::dtor(this) }
}

pub static RawMachineAssemblerTester_i32_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<i32, RawMachineAssemblerTester_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<i32, RawMachineAssemblerTester_i32> {
        destroy: RawMachineAssemblerTester_i32::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_i32::Generate,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssemblerTester_u32 {
    pub base_CallHelper_u32: CallHelper<u32>,
    pub base_DataHolder: DataHolder,
    pub base_Assembler_LoadStoreSimplificationReducer: Assembler_LoadStoreSimplificationReducer,
    pub kind_: CodeKind,
    pub code_: MaybeHandle<Code>,
}

impl rt::Destroy for RawMachineAssemblerTester_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineAssemblerTester_u32) { RawMachineAssemblerTester_u32::dtor(this) }
}

pub static RawMachineAssemblerTester_u32_VTABLE: rt::Const<(
    rt::VTable<RawMachineAssemblerTester_vtable<u32, RawMachineAssemblerTester_u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RawMachineAssemblerTester_vtable::<u32, RawMachineAssemblerTester_u32> {
        destroy: RawMachineAssemblerTester_u32::dtor,
        delete: |p0| unsafe {
            RawMachineAssemblerTester_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: RawMachineAssemblerTester_u32::Generate,
        _of: std::marker::PhantomData,
    },
},));

impl RawMachineAssemblerTester_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New(zone, MachineTypeForC_i32()) as *mut Signature<MachineType>,
        );
        DataHolder::ctor(&raw mut (*this).base_DataHolder, isolate, zone, MachineTypeForC_i32());
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        Assembler_LoadStoreSimplificationReducer::ctor(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::zone(&raw mut (*this).base_DataHolder),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_5a63(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
        p_7: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_d3fb(zone, MachineTypeForC_i32(), p, p_4, p_5, p_6, p_7)
                as *mut Signature<MachineType>,
        );
        DataHolder::ctor_MachineType_99cd(
            &raw mut (*this).base_DataHolder,
            isolate,
            zone,
            MachineTypeForC_i32(),
            p,
            p_4,
            p_5,
            p_6,
            p_7,
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        Assembler_LoadStoreSimplificationReducer::ctor(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::zone(&raw mut (*this).base_DataHolder),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_376f(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_26aa(zone, MachineTypeForC_i32(), p, p_4, p_5) as *mut Signature<MachineType>,
        );
        DataHolder::ctor_MachineType_97eb(
            &raw mut (*this).base_DataHolder,
            isolate,
            zone,
            MachineTypeForC_i32(),
            p,
            p_4,
            p_5,
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        Assembler_LoadStoreSimplificationReducer::ctor(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::zone(&raw mut (*this).base_DataHolder),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_MachineType(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType_MachineType(zone, MachineTypeForC_i32(), p, p_4) as *mut Signature<MachineType>,
        );
        DataHolder::ctor_MachineType_MachineType(
            &raw mut (*this).base_DataHolder,
            isolate,
            zone,
            MachineTypeForC_i32(),
            p,
            p_4,
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        Assembler_LoadStoreSimplificationReducer::ctor(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::zone(&raw mut (*this).base_DataHolder),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn ctor_MachineType(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, p: MachineType) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            CSignature::New_MachineType(zone, MachineTypeForC_i32(), p) as *mut Signature<MachineType>,
        );
        DataHolder::ctor_MachineType(&raw mut (*this).base_DataHolder, isolate, zone, MachineTypeForC_i32(), p);
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        Assembler_LoadStoreSimplificationReducer::ctor(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::zone(&raw mut (*this).base_DataHolder),
        );
        (*this).base_CallHelper_i32.vptr =
            &raw const RawMachineAssemblerTester_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Assembler_LoadStoreSimplificationReducer::dtor(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer);
        DataHolder::dtor(&raw mut (*this).base_DataHolder);
        CallHelper::<i32>::compiler_dtor_3c644(this as *mut CallHelper<i32>);
    }

    #[inline]
    pub unsafe fn Parameter(this: *mut Self, i: i32) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_32f76(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, i, RegisterRepresentation::FromMachineType(CallDescriptor::GetParameterType(DataHolder::call_descriptor(&raw mut (*this).base_DataHolder), i as usize)), std::ptr::null::<i8>())
    }

    #[inline]
    pub unsafe fn PointerConstant(this: *mut Self, value: *mut rt::c_void) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_IntPtrConstant_isize_d2c79(
            &raw mut (*this)
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            value as usize as isize,
        )
        .base
    }

    #[inline]
    pub unsafe fn LoadFromPointer(
        this: *mut Self,
        address: *mut rt::c_void,
        type_: MachineType,
        offset: i32,
    ) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_6eb62(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, Self::PointerConstant(this, address), LoadOp_Kind::RawAligned(), MemoryRepresentation::FromMachineType(type_), offset)
    }

    #[inline]
    pub unsafe fn Load(this: *mut Self, type_: MachineType, base: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::FromMachineType(type_);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_6eb62(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, base, LoadOp_Kind::RawAligned(), mem_rep, 0)
    }

    #[inline]
    pub unsafe fn StoreToPointer(
        this: *mut Self,
        address: *mut rt::c_void,
        rep: MachineRepresentation,
        value: OpIndex,
    ) {
        // Otherwise, we can use an offset instead of an Index.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_0f49f(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, Self::PointerConstant(this, address), value, LoadOp_Kind::RawAligned(), MemoryRepresentation::FromMachineRepresentation(rep), kNoWriteBarrier, 0, false, kTrustedPointerNullTag);
    }

    #[inline]
    pub unsafe fn Store(
        this: *mut Self,
        rep: MachineRepresentation,
        base: OpIndex,
        value: OpIndex,
        write_barrier: WriteBarrierKind,
    ) {
        let mem_rep = MemoryRepresentation::FromMachineRepresentation(rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_0f49f(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, base, value, LoadOp_Kind::RawAligned(), mem_rep, write_barrier, 0, false, kTrustedPointerNullTag);
    }

    #[inline]
    pub unsafe fn Int32GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Int32GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Uint32GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Uint32GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            (*this).code_ = Pipeline::GenerateTurboshaftCodeForTesting(
                DataHolder::call_descriptor(&raw mut (*this).base_DataHolder),
                DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self) {
        // We bind a block right at the start so that the test can start emitting
        // operations without always needing to bind a block first.
        let start_block = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            start_block,
            SourceLocation::CurrentIfDebug(),
        );
        // We emit the parameters now so that they appear at the beginning of the
        // graph (because the register allocator doesn't like it when Parameters are
        // not in the 1st block). Subsequent calls to `m.Parameter()` will reuse the
        // Parameters created here, thanks to Turboshaft's parameter cache (see
        // AssemblerOpInterface::Parameter).
        let mut i: usize = 0;
        while i < CallDescriptor::ParameterCount(DataHolder::call_descriptor(&raw mut (*this).base_DataHolder)) {
            Self::Parameter(this, i as i32);
            i = i.wrapping_add(1);
        }
    }
}

impl RawMachineAssemblerTester_u32 {
    #[inline]
    pub unsafe fn ctor_MachineType_8989(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        CallHelper::<u32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_237af(
            this as *mut CallHelper<u32>,
            isolate,
            CSignature::New_MachineType_0b6e(zone, MachineTypeForC_u32(), p, p_4, p_5, p_6)
                as *mut Signature<MachineType>,
        );
        DataHolder::ctor_MachineType_15e2(
            &raw mut (*this).base_DataHolder,
            isolate,
            zone,
            MachineTypeForC_u32(),
            p,
            p_4,
            p_5,
            p_6,
        );
        (*this).base_CallHelper_u32.vptr =
            &raw const RawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        Assembler_LoadStoreSimplificationReducer::ctor(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::graph(&raw mut (*this).base_DataHolder),
            DataHolder::zone(&raw mut (*this).base_DataHolder),
        );
        (*this).base_CallHelper_u32.vptr =
            &raw const RawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind_ = code_kind::FOR_TESTING;
        (*this).code_ = MaybeHandle::<Code>::new();
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Assembler_LoadStoreSimplificationReducer::dtor(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer);
        DataHolder::dtor(&raw mut (*this).base_DataHolder);
        CallHelper::<u32>::compiler_dtor_2f990(this as *mut CallHelper<u32>);
    }

    #[inline]
    pub unsafe fn Parameter(this: *mut Self, i: i32) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_32f76(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, i, RegisterRepresentation::FromMachineType(CallDescriptor::GetParameterType(DataHolder::call_descriptor(&raw mut (*this).base_DataHolder), i as usize)), std::ptr::null::<i8>())
    }

    #[inline]
    pub unsafe fn Int32GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Uint32GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*this).base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        if (*this).code_.base.is_null() {
            (*this).code_ = Pipeline::GenerateTurboshaftCodeForTesting(
                DataHolder::call_descriptor(&raw mut (*this).base_DataHolder),
                DataHolder::ts_pipeline_data(&raw mut (*this).base_DataHolder),
            );
        }
        Code::instruction_start((*this).code_.ToHandleChecked().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self) {
        // We bind a block right at the start so that the test can start emitting
        // operations without always needing to bind a block first.
        let start_block = Assembler_LoadStoreSimplificationReducer::NewBlock(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
        );
        Assembler_LoadStoreSimplificationReducer::Bind(
            &raw mut (*this).base_Assembler_LoadStoreSimplificationReducer,
            start_block,
            SourceLocation::CurrentIfDebug(),
        );
        // We emit the parameters now so that they appear at the beginning of the
        // graph (because the register allocator doesn't like it when Parameters are
        // not in the 1st block). Subsequent calls to `m.Parameter()` will reuse the
        // Parameters created here, thanks to Turboshaft's parameter cache (see
        // AssemblerOpInterface::Parameter).
        let mut i: usize = 0;
        while i < CallDescriptor::ParameterCount(DataHolder::call_descriptor(&raw mut (*this).base_DataHolder)) {
            Self::Parameter(this, i as i32);
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester<ReturnType> {
    pub base: RawMachineAssemblerTester_i32,
    pub test_graph_signature_: *mut CSignature,
    pub parameter_nodes_: [OpIndex; 4],
    pub return_param_: OpIndex,
    pub _of: std::marker::PhantomData<ReturnType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedRawMachineAssemblerTester_vtable<ReturnType> {
    pub destroy: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>),
    pub delete: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>),
    pub Generate: unsafe fn(*mut BufferedRawMachineAssemblerTester<ReturnType>) -> usize,
    pub _of: std::marker::PhantomData<ReturnType>,
}

impl rt::Destroy for BufferedRawMachineAssemblerTester<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<f64>) {
        BufferedRawMachineAssemblerTester::<f64>::turboshaft_dtor_dbe87(this)
    }
}

pub static BufferedRawMachineAssemblerTester_f64_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<f64> {
        destroy: BufferedRawMachineAssemblerTester::<f64>::turboshaft_dtor_dbe87,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f64>::turboshaft_dtor_dbe87(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<f64>::turboshaft_Generate_8fad2,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<f64> {
    #[inline]
    pub unsafe fn turboshaft_dtor_dbe87(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_424d(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_5a63(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes_ as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes_),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param_ = OpIndex::new();
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut OpIndex).add(i) = RawMachineAssemblerTester_i32::Load(
                this as *mut RawMachineAssemblerTester_i32,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, i as i32),
            );
            i = i.wrapping_add(1);
        }
        (*this).return_param_ = RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, 4);
    }

    #[inline]
    pub unsafe fn turboshaft_Generate_8fad2(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    /// The BufferedRawMachineAssemblerTester adds a Store node to the IR graph
    /// to store the graph's return value in memory. The memory address for the
    /// Store node is provided as a parameter. By storing the return value in
    /// memory it is possible to return 64 bit values.
    #[inline]
    pub unsafe fn turboshaft_Return_OpIndex_18d41(this: *mut Self, input: OpIndex) {
        if MachineTypeForC_f64().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTester_i32::Store(this as *mut RawMachineAssemblerTester_i32, MachineType::PointerRepresentation(), (*this).return_param_, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_BitcastTaggedToWordPtr_V_Object_82ee0(&raw mut (*this).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<Object>::new_OpIndex(input)).base, kNoWriteBarrier);
        } else {
            RawMachineAssemblerTester_i32::Store(
                this as *mut RawMachineAssemblerTester_i32,
                MachineTypeForC_f64().representation(),
                (*this).return_param_,
                input,
                kNoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*this)
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*this)
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1234,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f64_f64(this: *mut Self, mut p: u32, mut p_2: u32, mut p_3: f64, mut p_4: f64) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_u32_u32_f64_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_f64_f64(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: f64,
        mut p_4: f64,
    ) -> f64 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f64;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f64>());
        CSignature::VerifyParams_usize_usize_f64_f64((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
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

impl rt::Destroy for BufferedRawMachineAssemblerTester<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<f32>) {
        BufferedRawMachineAssemblerTester::<f32>::turboshaft_dtor_4c8ce(this)
    }
}

pub static BufferedRawMachineAssemblerTester_f32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<f32> {
        destroy: BufferedRawMachineAssemblerTester::<f32>::turboshaft_dtor_4c8ce,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<f32>::turboshaft_dtor_4c8ce(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<f32>::turboshaft_Generate_9f3d7,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<f32> {
    #[inline]
    pub unsafe fn turboshaft_dtor_4c8ce(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_5998(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_5a63(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes_ as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes_),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param_ = OpIndex::new();
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut OpIndex).add(i) = RawMachineAssemblerTester_i32::Load(
                this as *mut RawMachineAssemblerTester_i32,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, i as i32),
            );
            i = i.wrapping_add(1);
        }
        (*this).return_param_ = RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, 4);
    }

    #[inline]
    pub unsafe fn turboshaft_Generate_9f3d7(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn turboshaft_Return_OpIndex_cb654(this: *mut Self, input: OpIndex) {
        if MachineTypeForC_f32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTester_i32::Store(this as *mut RawMachineAssemblerTester_i32, MachineType::PointerRepresentation(), (*this).return_param_, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_BitcastTaggedToWordPtr_V_Object_82ee0(&raw mut (*this).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<Object>::new_OpIndex(input)).base, kNoWriteBarrier);
        } else {
            RawMachineAssemblerTester_i32::Store(
                this as *mut RawMachineAssemblerTester_i32,
                MachineTypeForC_f32().representation(),
                (*this).return_param_,
                input,
                kNoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*this)
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*this)
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1234,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f32_f32(this: *mut Self, mut p: u32, mut p_2: u32, mut p_3: f32, mut p_4: f32) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_u32_u32_f32_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_f32_f32(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: f32,
        mut p_4: f32,
    ) -> f32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value = 0.0f32;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<f32>());
        CSignature::VerifyParams_usize_usize_f32_f32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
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

impl rt::Destroy for BufferedRawMachineAssemblerTester<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<u32>) {
        BufferedRawMachineAssemblerTester::<u32>::turboshaft_dtor_52992(this)
    }
}

pub static BufferedRawMachineAssemblerTester_u32_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<u32> {
        destroy: BufferedRawMachineAssemblerTester::<u32>::turboshaft_dtor_52992,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<u32>::turboshaft_dtor_52992(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<u32>::turboshaft_Generate_45839,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<u32> {
    #[inline]
    pub unsafe fn turboshaft_dtor_52992(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_e398(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_5a63(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes_ as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes_),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param_ = OpIndex::new();
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut OpIndex).add(i) = RawMachineAssemblerTester_i32::Load(
                this as *mut RawMachineAssemblerTester_i32,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, i as i32),
            );
            i = i.wrapping_add(1);
        }
        (*this).return_param_ = RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, 4);
    }

    #[inline]
    pub unsafe fn turboshaft_Generate_45839(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn turboshaft_Return_OpIndex_41345(this: *mut Self, input: OpIndex) {
        if MachineTypeForC_u32().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTester_i32::Store(this as *mut RawMachineAssemblerTester_i32, MachineType::PointerRepresentation(), (*this).return_param_, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_BitcastTaggedToWordPtr_V_Object_82ee0(&raw mut (*this).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<Object>::new_OpIndex(input)).base, kNoWriteBarrier);
        } else {
            RawMachineAssemblerTester_i32::Store(
                this as *mut RawMachineAssemblerTester_i32,
                MachineTypeForC_u32().representation(),
                (*this).return_param_,
                input,
                kNoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*this)
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*this)
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1234,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn Call_u32_u32_i32_i32(this: *mut Self, mut p: u32, mut p_2: u32, mut p_3: i32, mut p_4: i32) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_u32_u32_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_i32_i32(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: i32,
        mut p_4: i32,
    ) -> u32 {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: u32 = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<u32>());
        CSignature::VerifyParams_usize_usize_i32_i32((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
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

impl rt::Destroy for BufferedRawMachineAssemblerTester<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BufferedRawMachineAssemblerTester<usize>) {
        BufferedRawMachineAssemblerTester::<usize>::turboshaft_dtor_948c7(this)
    }
}

pub static BufferedRawMachineAssemblerTester_usize_VTABLE: rt::Const<(
    rt::VTable<BufferedRawMachineAssemblerTester_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedRawMachineAssemblerTester_vtable::<usize> {
        destroy: BufferedRawMachineAssemblerTester::<usize>::turboshaft_dtor_948c7,
        delete: |p0| unsafe {
            BufferedRawMachineAssemblerTester::<usize>::turboshaft_dtor_948c7(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: BufferedRawMachineAssemblerTester::<usize>::turboshaft_Generate_4457d,
        _of: std::marker::PhantomData,
    },
},));

impl BufferedRawMachineAssemblerTester<usize> {
    #[inline]
    pub unsafe fn turboshaft_dtor_948c7(this: *mut Self) {
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn ctor_MachineType_0efe(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        p: MachineType,
        p_4: MachineType,
        p_5: MachineType,
        p_6: MachineType,
    ) {
        RawMachineAssemblerTester_i32::ctor_MachineType_5a63(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
            MachineType::Pointer(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BufferedRawMachineAssemblerTester_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_graph_signature_ = CSignature::New_MachineType_0b6e(zone, MachineType::Int32(), p, p_4, p_5, p_6);
        rt::construct_array(
            &raw mut (*this).parameter_nodes_ as *mut OpIndex,
            rt::len(&raw const (*this).parameter_nodes_),
            |e_1| *e_1 = OpIndex::new(),
        );
        (*this).return_param_ = OpIndex::new();
        let mut p_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [p, p_4, p_5, p_6] };
        let mut i: usize = 0;
        while i < p_arr.__Cr_size_const_2ee19() {
            *(&raw mut (*this).parameter_nodes_ as *mut OpIndex).add(i) = RawMachineAssemblerTester_i32::Load(
                this as *mut RawMachineAssemblerTester_i32,
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut p_arr, i),
                RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, i as i32),
            );
            i = i.wrapping_add(1);
        }
        (*this).return_param_ = RawMachineAssemblerTester_i32::Parameter(this as *mut RawMachineAssemblerTester_i32, 4);
    }

    #[inline]
    pub unsafe fn turboshaft_Generate_4457d(this: *mut Self) -> usize {
        RawMachineAssemblerTester_i32::Generate(this as *mut RawMachineAssemblerTester_i32)
    }

    #[inline]
    pub unsafe fn turboshaft_Return_OpIndex_37aef(this: *mut Self, input: OpIndex) {
        if MachineTypeForC_usize().IsTagged() {
            // Since we are returning values via storing to off-heap location
            // generate full-word store here.
            RawMachineAssemblerTester_i32::Store(this as *mut RawMachineAssemblerTester_i32, MachineType::PointerRepresentation(), (*this).return_param_, AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_BitcastTaggedToWordPtr_V_Object_82ee0(&raw mut (*this).base.base_Assembler_LoadStoreSimplificationReducer.base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<Object>::new_OpIndex(input)).base, kNoWriteBarrier);
        } else {
            RawMachineAssemblerTester_i32::Store(
                this as *mut RawMachineAssemblerTester_i32,
                MachineTypeForC_usize().representation(),
                (*this).return_param_,
                input,
                kNoWriteBarrier,
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Return_OpIndex_98461(
            &raw mut (*this)
                .base
                .base_Assembler_LoadStoreSimplificationReducer
                .base_LoadStoreSimplificationReducer_f9ee
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Constant_i32_47dbb(
                &raw mut (*this)
                    .base
                    .base_Assembler_LoadStoreSimplificationReducer
                    .base_LoadStoreSimplificationReducer_f9ee
                    .base
                    .base
                    .base,
                1234,
            )
            .base,
        );
    }

    #[inline]
    pub unsafe fn Call_u32_u32_usize_usize(
        this: *mut Self,
        mut p: u32,
        mut p_2: u32,
        mut p_3: usize,
        mut p_4: usize,
    ) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_u32_u32_usize_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
            this as *mut CallHelper<i32>,
            &raw mut p as *mut rt::c_void,
            &raw mut p_2 as *mut rt::c_void,
            &raw mut p_3 as *mut rt::c_void,
            &raw mut p_4 as *mut rt::c_void,
            &raw mut return_value as *mut rt::c_void,
        );
        return_value
    }

    #[inline]
    pub unsafe fn Call_usize_usize_usize_usize(
        this: *mut Self,
        mut p: usize,
        mut p_2: usize,
        mut p_3: usize,
        mut p_4: usize,
    ) -> usize {
        let mut zap_data: [usize; 2] = [kZapValue, kZapValue];
        let mut return_value: usize = 0;
        MemCopy(&raw mut return_value as *mut rt::c_void, &raw mut zap_data as *const rt::c_void, size_of::<usize>());
        CSignature::VerifyParams_usize_usize_usize_usize((*this).test_graph_signature_ as *mut Signature<MachineType>);
        CallHelper::<i32>::Call_void_ptr_200d(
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

impl<ReturnType: Copy> BufferedRawMachineAssemblerTester<ReturnType> {
    /// The BufferedRawMachineAssemblerTester does not pass parameters directly
    /// to the constructed IR graph. Instead it passes a pointer to the parameter
    /// to the IR graph, and adds Load nodes to the IR graph to load the
    /// parameters from memory. Thereby it is possible to pass 64 bit parameters
    /// to the IR graph.
    #[inline]
    pub unsafe fn Parameter(this: *mut Self, index: usize) -> OpIndex {
        let _cmp = CmpGTImpl_usize_usize(rt::len(&raw const (*this).parameter_nodes_), index);
        rt::check!(_cmp, V8_Fatal, c"(sizeof(ArraySizeHelper(parameter_nodes_))) > index");
        *(&raw mut (*this).parameter_nodes_ as *mut OpIndex).add(index)
    }
}

pub type TurboshaftBinop = i32;
pub mod turboshaft_binop {
    pub const kWord32Add: i32 = 0;
    pub const kWord32Sub: i32 = 1;
    pub const kWord32Mul: i32 = 2;
    pub const kWord32BitwiseAnd: i32 = 3;
    pub const kWord32BitwiseOr: i32 = 4;
    pub const kWord32BitwiseXor: i32 = 5;
    pub const kWord64Add: i32 = 6;
    pub const kWord64Sub: i32 = 7;
    pub const kWord64Mul: i32 = 8;
    pub const kWord64BitwiseAnd: i32 = 9;
    pub const kWord64BitwiseOr: i32 = 10;
    pub const kWord64BitwiseXor: i32 = 11;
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
    pub unsafe fn MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
        self,
        m: *mut Assembler_LoadStoreSimplificationReducer,
        a: OpIndex,
        b: OpIndex,
    ) -> OpIndex {
        self.MakeNode(m, a, b)
    }

    #[inline]
    pub unsafe fn MakeNode(self, m: *mut Assembler_LoadStoreSimplificationReducer, a: OpIndex, b: OpIndex) -> OpIndex {
        match self.op {
            turboshaft_binop::kWord32Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b8376(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)).base,
            turboshaft_binop::kWord32Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_df050(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)).base,
            turboshaft_binop::kWord32Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_12925(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)).base,
            turboshaft_binop::kWord32BitwiseAnd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_088af(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)).base,
            turboshaft_binop::kWord32BitwiseOr => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6265c(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)).base,
            turboshaft_binop::kWord32BitwiseXor => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32BitwiseXor_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f74e2(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)).base,
            turboshaft_binop::kWord64Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a4498(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)).base,
            turboshaft_binop::kWord64Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f0667(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)).base,
            turboshaft_binop::kWord64Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Mul_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b75f4(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)).base,
            turboshaft_binop::kWord64BitwiseAnd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_cd0d8(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)).base,
            turboshaft_binop::kWord64BitwiseOr => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64BitwiseOr_ConstOrV_Word64_usize_ConstOrV_Word64_usize_64b80(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)).base,
            turboshaft_binop::kWord64BitwiseXor => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_882d8(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl IntBinopWrapper<u32> {
    #[inline]
    pub unsafe fn eval(self, a: u32, b: u32) -> u32 {
        match self.op {
            turboshaft_binop::kWord32Add | turboshaft_binop::kWord64Add => return a.wrapping_add(b),
            turboshaft_binop::kWord32Sub | turboshaft_binop::kWord64Sub => return a.wrapping_sub(b),
            turboshaft_binop::kWord32Mul | turboshaft_binop::kWord64Mul => return a.wrapping_mul(b),
            turboshaft_binop::kWord32BitwiseAnd | turboshaft_binop::kWord64BitwiseAnd => return a & b,
            turboshaft_binop::kWord32BitwiseOr | turboshaft_binop::kWord64BitwiseOr => return a | b,
            turboshaft_binop::kWord32BitwiseXor | turboshaft_binop::kWord64BitwiseXor => return a ^ b,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl IntBinopWrapper<usize> {
    #[inline]
    pub unsafe fn eval_usize(self, a: usize, b: usize) -> usize {
        match self.op {
            turboshaft_binop::kWord32Add | turboshaft_binop::kWord64Add => return a.wrapping_add(b),
            turboshaft_binop::kWord32Sub | turboshaft_binop::kWord64Sub => return a.wrapping_sub(b),
            turboshaft_binop::kWord32Mul | turboshaft_binop::kWord64Mul => return a.wrapping_mul(b),
            turboshaft_binop::kWord32BitwiseAnd | turboshaft_binop::kWord64BitwiseAnd => return a & b,
            turboshaft_binop::kWord32BitwiseOr | turboshaft_binop::kWord64BitwiseOr => return a | b,
            turboshaft_binop::kWord32BitwiseXor | turboshaft_binop::kWord64BitwiseXor => return a ^ b,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub type TurboshaftComparison = i32;
pub mod turboshaft_comparison {
    pub const kTaggedEqual: i32 = 0;
    pub const kWord32Equal: i32 = 1;
    pub const kInt32LessThan: i32 = 2;
    pub const kInt32LessThanOrEqual: i32 = 3;
    pub const kUint32LessThan: i32 = 4;
    pub const kUint32LessThanOrEqual: i32 = 5;
    pub const kWord64Equal: i32 = 6;
    pub const kInt64LessThan: i32 = 7;
    pub const kInt64LessThanOrEqual: i32 = 8;
    pub const kUint64LessThan: i32 = 9;
    pub const kUint64LessThanOrEqual: i32 = 10;
    pub const kFloat32Equal: i32 = 11;
    pub const kFloat32LessThan: i32 = 12;
    pub const kFloat32LessThanOrEqual: i32 = 13;
    pub const kFloat64Equal: i32 = 14;
    pub const kFloat64LessThan: i32 = 15;
    pub const kFloat64LessThanOrEqual: i32 = 16;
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
    pub unsafe fn MakeNode_Assembler_LoadStoreSimplificationReducer_ref(
        self,
        m: *mut Assembler_LoadStoreSimplificationReducer,
        a: OpIndex,
        b: OpIndex,
    ) -> V<WordWithBits<32>> {
        self.MakeNode(m, a, b)
    }

    #[inline]
    pub unsafe fn MakeNode(
        self,
        m: *mut Assembler_LoadStoreSimplificationReducer,
        a: OpIndex,
        b: OpIndex,
    ) -> V<WordWithBits<32>> {
        match self.op {
            turboshaft_comparison::kTaggedEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_8cc71(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<MaybeObject>::new_OpIndex(a), V::<MaybeObject>::new_OpIndex(b)),
            turboshaft_comparison::kWord32Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_26ad3(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)),
            turboshaft_comparison::kInt32LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0e597(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)),
            turboshaft_comparison::kInt32LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_88af9(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)),
            turboshaft_comparison::kUint32LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8d68e(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)),
            turboshaft_comparison::kUint32LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_49197(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(a), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(b)),
            turboshaft_comparison::kWord64Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b016b(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)),
            turboshaft_comparison::kInt64LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_693a8(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)),
            turboshaft_comparison::kInt64LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Int64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_645dd(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)),
            turboshaft_comparison::kUint64LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_fee56(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)),
            turboshaft_comparison::kUint64LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_612dd(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(a), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(b)),
            turboshaft_comparison::kFloat32Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_7a2a1(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(a), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(b)),
            turboshaft_comparison::kFloat32LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3c990(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(a), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(b)),
            turboshaft_comparison::kFloat32LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_1cac5(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(a), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(b)),
            turboshaft_comparison::kFloat64Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_07867(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(a), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(b)),
            turboshaft_comparison::kFloat64LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_57cc7(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(a), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(b)),
            turboshaft_comparison::kFloat64LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_dddb0(&raw mut (*m).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(a), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(b)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Int32Compare(self, a: i32, b: i32) -> bool {
        match self.op {
            turboshaft_comparison::kWord32Equal | turboshaft_comparison::kTaggedEqual => a == b,
            turboshaft_comparison::kInt32LessThan => a < b,
            turboshaft_comparison::kInt32LessThanOrEqual => a <= b,
            turboshaft_comparison::kUint32LessThan => (a as u32) < b as u32,
            turboshaft_comparison::kUint32LessThanOrEqual => a as u32 <= b as u32,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn Int64Compare(self, a: isize, b: isize) -> bool {
        match self.op {
            turboshaft_comparison::kWord64Equal | turboshaft_comparison::kTaggedEqual => a == b,
            turboshaft_comparison::kInt64LessThan => a < b,
            turboshaft_comparison::kInt64LessThanOrEqual => a <= b,
            turboshaft_comparison::kUint64LessThan => (a as usize) < b as usize,
            turboshaft_comparison::kUint64LessThanOrEqual => a as usize <= b as usize,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn Float32Compare(self, a: f32, b: f32) -> bool {
        match self.op {
            turboshaft_comparison::kFloat32Equal => a == b,
            turboshaft_comparison::kFloat32LessThan => a < b,
            turboshaft_comparison::kFloat32LessThanOrEqual => a <= b,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn Float64Compare(self, a: f64, b: f64) -> bool {
        match self.op {
            turboshaft_comparison::kFloat64Equal => a == b,
            turboshaft_comparison::kFloat64LessThan => a < b,
            turboshaft_comparison::kFloat64LessThanOrEqual => a <= b,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

/// A small closure class to generate code for a function of two inputs that
/// produces a single output so that it can be used in many different contexts.
/// The {expected()} method should compute the expected output for a given
/// pair of inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGen_i32_vtable {
    pub gen_: unsafe fn(*mut BinopGen_i32, *mut RawMachineAssemblerTester_i32, u32, u32),
    pub expected: unsafe fn(*mut BinopGen_i32, i32, i32) -> i32,
    pub destroy: unsafe fn(*mut BinopGen_i32),
    pub delete: unsafe fn(*mut BinopGen_i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopGen_i32 {
    pub vptr: *const rt::Table,
}

pub static BinopGen_i32_VTABLE: rt::Const<(rt::VTable<BinopGen_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinopGen_i32_vtable {
        gen_: |p0, p1, p2, p3| rt::pure_virtual(),
        expected: |p0, p1, p2| rt::pure_virtual(),
        destroy: BinopGen_i32::dtor,
        delete: |p0| unsafe {
            BinopGen_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BinopGen_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BinopGen_i32_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// A helper class to generate various combination of input shape combinations
/// and run the generated code to ensure it produces the correct results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopInputShapeTester {
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub gen_: *mut BinopGen_i32,
    pub input_a: i32,
    pub input_b: i32,
}

impl Int32BinopInputShapeTester {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, zone: *mut Zone, g: *mut BinopGen_i32) -> Self {
        Self { isolate_: isolate, zone_: zone, gen_: g, input_a: 0, input_b: 0 }
    }
}
