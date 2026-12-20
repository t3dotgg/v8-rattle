// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-native-calls-unittest.cc

use crate::builtin_definitions::builtin;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1082_b1082, __Cr_unique_ptr_a35d_2a35d, __Cr_unique_ptr_c833_ac833, __Cr_unique_ptr_c87e_5c87e,
    __Cr_unique_ptr_dc35_0dc35, __Cr_unique_ptr_df33_fdf33, __Cr_unique_ptr_ff11_eff11, make_unique_T_712,
    unique_ptr_0033, unique_ptr_04fe, unique_ptr_0557, unique_ptr_06fe, unique_ptr_0af7, unique_ptr_13d3,
    unique_ptr_1cf5, unique_ptr_2218, unique_ptr_25c7, unique_ptr_277f, unique_ptr_2b99, unique_ptr_2f40,
    unique_ptr_2f73, unique_ptr_362c, unique_ptr_37b4, unique_ptr_3e2f, unique_ptr_4c49, unique_ptr_4e94,
    unique_ptr_52ae, unique_ptr_59ab, unique_ptr_5e56, unique_ptr_696f, unique_ptr_6cfe, unique_ptr_6d18,
    unique_ptr_7243, unique_ptr_8823, unique_ptr_89af, unique_ptr_8c4a, unique_ptr_9188, unique_ptr_927c,
    unique_ptr_9ef2, unique_ptr_LinkageAllocator, unique_ptr_a121, unique_ptr_a898, unique_ptr_ac2a, unique_ptr_b19e,
    unique_ptr_b647, unique_ptr_b88e, unique_ptr_bc23, unique_ptr_c163, unique_ptr_c23a, unique_ptr_c6d8,
    unique_ptr_cf40, unique_ptr_d11c, unique_ptr_d14d, unique_ptr_dd02, unique_ptr_df9a, unique_ptr_e3d7,
    unique_ptr_e590, unique_ptr_f518, unique_ptr_f82a, unique_ptr_feb5, unique_ptr_ff21,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_Register, vector_XMMRegister};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    ElementSizeLog2Of, IsFloatingPoint, MachineType, machine_representation, machine_semantic,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_base::{RegisterBase, kNumRegisters};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilder_8166, SignatureBuilder_MachineSignature_MachineType};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    JSParameterCount, kDontAdaptArgumentsSentinel, kDoubleSize, kInvalidWasmSignatureHash, kSystemPointerSize,
};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::logging::{CmpEQImpl_isize_isize, CmpGEImpl_i32_i32};
use crate::src::copies::base::overflowing_math::AddWithWraparound_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::{HeapObject, IsCode_Tagged_HeapObject};
use crate::src::sandbox::code_entrypoint_tag::kCodeEntrypointTagForTesting;
use crate::src::wasm::wasm_linkage::LinkageAllocator;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, MachineTypeForC_f32, MachineTypeForC_f64, MachineTypeForC_i32, MachineTypeForC_isize,
};
use crate::test_::common::call_tester::{CallHelper, CodeRunner_i32};
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::BufferedRawMachineAssemblerTester;
use crate::test_::unittests::compiler::graph_and_builders::GraphAndBuilders;
use crate::test_::unittests::copies::test_::common::c_signature::CSignatureOf_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// Picks a representative pair of integers from the given range.
/// If there are less than {max_pairs} possible pairs, do them all, otherwise try
/// to select a representative set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pairs {
    pub range_: i32,
    pub codes_: *const i32,
    pub max_pairs_: i32,
    pub counter_: i32,
}

impl Pairs {
    #[inline]
    pub unsafe fn new(max_pairs: i32, range: i32, codes: *const i32) -> Self {
        let mut this = Self { range_: range, codes_: codes, max_pairs_: 0, counter_: 0 };
        this.max_pairs_ = max_pairs.min(this.range_.wrapping_mul(this.range_));
        this.counter_ = 0;
        this
    }

    #[inline]
    pub unsafe fn More(this: *mut Self) -> bool { (*this).counter_ < (*this).max_pairs_ }

    #[inline]
    pub unsafe fn Next(this: *mut Self, r0: *mut i32, r1: *mut i32, same_is_ok: bool) {
        loop {
            // Find the next pair.
            if Self::exhaustive(this) {
                *r0 = *(*this).codes_.offset(rt::rem((*this).counter_, (*this).range_) as isize);
                *r1 = *(*this).codes_.offset(rt::div((*this).counter_, (*this).range_) as isize);
            } else {
                // Try each integer at least once for both r0 and r1.
                let index = (*this).counter_ / 2;
                if ((*this).counter_ & 1) != 0 {
                    *r0 = *(*this).codes_.offset(rt::rem(index, (*this).range_) as isize);
                    *r1 = *(*this).codes_.offset(rt::div(index, (*this).range_) as isize);
                } else {
                    *r1 = *(*this).codes_.offset(rt::rem(index, (*this).range_) as isize);
                    *r0 = *(*this).codes_.offset(rt::div(index, (*this).range_) as isize);
                }
            }
            (*this).counter_ = (*this).counter_.wrapping_add(1);
            if same_is_ok || *r0 != *r1 {
                break;
            }
            if (*this).counter_ == (*this).max_pairs_ {
                // For the last hurrah, reg#0 with reg#n-1
                *r0 = *(*this).codes_.add(0);
                *r1 = *(*this).codes_.offset((*this).range_.wrapping_sub(1) as isize);
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn exhaustive(this: *mut Self) -> bool {
        (*this).max_pairs_ == (*this).range_.wrapping_mul((*this).range_)
    }
}

/// Pairs of general purpose registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterPairs {
    pub base: Pairs,
}

impl RegisterPairs {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Pairs::new(
                100,
                RegisterConfiguration::num_allocatable_general_registers(RegisterConfiguration::Default_()),
                RegisterConfiguration::allocatable_general_codes(RegisterConfiguration::Default_()),
            ),
        }
    }
}

/// Pairs of double registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64RegisterPairs {
    pub base: Pairs,
}

impl Float64RegisterPairs {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Pairs::new(
                100,
                RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()),
                RegisterConfiguration::allocatable_double_codes(RegisterConfiguration::Default_()),
            ),
        }
    }
}

/// Helper for allocating either an GP or FP reg, or the next stack slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocator {
    pub gp_: vector_Register,
    pub fp_: vector_XMMRegister,
    pub reg_allocator_: unique_ptr_LinkageAllocator,
    pub stack_offset_: i32,
}

impl rt::Destroy for Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Allocator) { Allocator::dtor(this) }
}

impl Allocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_LinkageAllocator::__Cr_dtor_e449d(&raw mut (*this).reg_allocator_);
        vector_XMMRegister::__Cr_dtor_6810b(&raw mut (*this).fp_);
        vector_Register::__Cr_dtor_6810b(&raw mut (*this).gp_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, gp: *mut i32, gpc: i32, fp: *mut i32, fpc: i32) {
        (*this).gp_ = vector_Register::new();
        (*this).fp_ = vector_XMMRegister::new();
        (*this).reg_allocator_ = unique_ptr_LinkageAllocator::new_157();
        (*this).stack_offset_ = 0;
        for i in 0..gpc {
            vector_Register::__Cr_push_back_T_780bf(
                &raw mut (*this).gp_,
                RegisterBase::<Register>::internal_from_code_i8_468cf(*gp.offset(i as isize) as i8),
            );
        }
        for i in 0..fpc {
            vector_XMMRegister::__Cr_push_back_T_780bf(
                &raw mut (*this).fp_,
                RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(*fp.offset(i as isize) as i8),
            );
        }
        Self::Reset(this);
    }

    #[inline]
    pub unsafe fn stack_offset(this: *const Self) -> i32 { (*this).stack_offset_ }

    #[inline]
    pub unsafe fn Next(this: *mut Self, type_: MachineType) -> LinkageLocation {
        if IsFloatingPoint(type_.representation()) {
            // Allocate a floating point register/stack location.
            if LinkageAllocator::CanAllocateFP((*this).reg_allocator_.op_arrow(), type_.representation()) {
                let code = LinkageAllocator::NextFpReg((*this).reg_allocator_.op_arrow(), type_.representation());
                LinkageLocation::ForRegister(code, type_)
            } else {
                let offset: i32 = (-1i32).wrapping_sub((*this).stack_offset_);
                (*this).stack_offset_ = (*this).stack_offset_.wrapping_add(Self::StackWords(this, type_));
                LinkageLocation::ForCallerFrameSlot(offset, type_)
            }
        } else {
            // Allocate a general purpose register/stack location.
            if LinkageAllocator::CanAllocateGP((*this).reg_allocator_.op_arrow()) {
                let code = LinkageAllocator::NextGpReg((*this).reg_allocator_.op_arrow());
                LinkageLocation::ForRegister(code, type_)
            } else {
                let offset: i32 = (-1i32).wrapping_sub((*this).stack_offset_);
                (*this).stack_offset_ = (*this).stack_offset_.wrapping_add(Self::StackWords(this, type_));
                LinkageLocation::ForCallerFrameSlot(offset, type_)
            }
        }
    }

    #[inline]
    pub unsafe fn StackWords(this: *mut Self, type_: MachineType) -> i32 {
        let size: i32 = 1i32.wrapping_shl(ElementSizeLog2Of(type_.representation()) as u32);
        if size <= kSystemPointerSize { 1 } else { size / kSystemPointerSize }
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).stack_offset_ = 0;
        unique_ptr_LinkageAllocator::__Cr_reset_T_3fbf5(
            &raw mut (*this).reg_allocator_,
            rt::new_at(
                rt::operator_new(size_of::<LinkageAllocator>()) as *mut LinkageAllocator,
                LinkageAllocator::new(
                    vector_Register::data(&raw mut (*this).gp_),
                    vector_Register::size(&raw const (*this).gp_) as i32,
                    vector_XMMRegister::data(&raw mut (*this).fp_),
                    vector_XMMRegister::size(&raw const (*this).fp_) as i32,
                    std::ptr::null::<XMMRegister>(),
                    0,
                ),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfig {
    pub params: *mut Allocator,
    pub rets: *mut Allocator,
}

impl RegisterConfig {
    #[inline]
    pub unsafe fn new(p: *mut Allocator, r: *mut Allocator) -> Self { Self { params: p, rets: r } }

    #[inline]
    pub unsafe fn Create(this: *mut Self, zone: *mut Zone, msig: *mut Signature<MachineType>) -> *mut CallDescriptor {
        Allocator::Reset((*this).rets);
        Allocator::Reset((*this).params);
        let mut locations = SignatureBuilder_8166::new(
            zone,
            Signature::<MachineType>::return_count(msig),
            Signature::<MachineType>::parameter_count(msig),
        );
        // Add return location(s).
        let return_count = locations.return_count_ as i32;
        for i in 0..return_count {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                Allocator::Next((*this).rets, Signature::<MachineType>::GetReturn(msig, i as usize)),
            );
        }
        // Add register and/or stack parameter(s).
        let parameter_count = Signature::<MachineType>::parameter_count(msig) as i32;
        for i in 0..parameter_count {
            SignatureBuilder_8166::AddParam_LinkageLocation(
                &raw mut locations,
                Allocator::Next((*this).params, Signature::<MachineType>::GetParam(msig, i as usize)),
            );
        }
        let kCalleeSaveRegisters = RegListBase::<Register>::new();
        let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::ForAnyRegister(MachineType::None_());
        let stack_param_count = Allocator::stack_offset((*this).params);
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp regs
        Zone::New_CallDescriptor(
            zone,
            CallDescriptor::kCallCodeObject,
            kCodeEntrypointTagForTesting,
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            stack_param_count as usize,
            Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            kCalleeSaveRegisters,
            kCalleeSaveFPRegisters,
            Flags::<u32, u32>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
            c"c-call".as_ptr(),
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }
}

pub const local_kMaxParamCount_34b8c: i32 = 64;

pub static kIntTypes: rt::Global<[MachineType; (local_kMaxParamCount_34b8c + 1) as usize]> = rt::Global::new([
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
]);

/// For making uniform int32 signatures shorter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32Signature {
    pub base: Signature<MachineType>,
}

impl Int32Signature {
    #[inline]
    pub unsafe fn new(param_count: i32) -> Self {
        let this =
            Self { base: Signature::<MachineType>::new(1, param_count as usize, kIntTypes.p() as *const MachineType) };
        let _cmp = CmpGEImpl_i32_i32(local_kMaxParamCount_34b8c, param_count);
        rt::check!(_cmp, V8_Fatal, c"kMaxParamCount >= param_count");
        this
    }
}

pub unsafe fn CompileGraph(
    isolate: *mut Isolate,
    name: *const i8,
    call_descriptor: *mut CallDescriptor,
    graph: *mut TFGraph,
    schedule: *mut Schedule,
) -> Handle<Code> {
    rt::local!(info, OptimizedCompilationInfo);
    OptimizedCompilationInfo::ctor(
        info,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"testing".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        TFGraph::zone(graph),
        code_kind::FOR_TESTING,
        builtin::NoBuiltinId,
    );
    let _info = rt::guard(info);
    let code = Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
        info,
        isolate,
        call_descriptor,
        graph,
        &AssemblerOptions::Default_(isolate),
        schedule,
    )
    .ToHandleChecked();
    code
}

pub unsafe fn WrapWithCFunction(
    isolate: *mut Isolate,
    inner: Handle<Code>,
    call_descriptor: *mut CallDescriptor,
) -> DirectHandle<Code> {
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"WrapWithCFunction".as_ptr());
    let _zone = rt::guard(zone);
    let param_count = CallDescriptor::ParameterCount(call_descriptor) as i32;
    rt::local!(caller, GraphAndBuilders);
    GraphAndBuilders::ctor(caller, zone);
    let b = caller;
    let start = TFGraph::NewNode(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Start(GraphAndBuilders::common(b), param_count.wrapping_add(3)),
    );
    TFGraph::SetStart(GraphAndBuilders::graph(b), start);
    let target = TFGraph::NewNode(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::HeapConstant(
            GraphAndBuilders::common(b),
            &Handle::<HeapObject>::new_T_172::<Code>(inner),
        ),
    );
    // Add arguments to the call.
    let args = Zone::AllocateArray::<*mut Node>(zone, param_count.wrapping_add(3) as usize);
    let mut index: i32 = 0;
    let v_1 = index;
    index = v_1.wrapping_add(1);
    *args.offset(v_1 as isize) = target;
    for i in 0..param_count {
        *args.offset(index as isize) = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphAndBuilders::graph(b),
            CommonOperatorBuilder::Parameter(GraphAndBuilders::common(b), i, std::ptr::null::<i8>()),
            start,
        );
        index = index.wrapping_add(1);
    }
    let v_2 = index;
    index = v_2.wrapping_add(1);
    *args.offset(v_2 as isize) = start; // effect.
    let v_3 = index;
    index = v_3.wrapping_add(1);
    *args.offset(v_3 as isize) = start; // control.
    // Build the call and return nodes.
    let call = TFGraph::NewNode_i32(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Call(GraphAndBuilders::common(b), call_descriptor),
        param_count.wrapping_add(3),
        args,
        false,
    );
    let zero = TFGraph::NewNode(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Int32Constant(GraphAndBuilders::common(b), 0),
    );
    let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Return(GraphAndBuilders::common(b), 1),
        zero,
        call,
        call,
        start,
    );
    TFGraph::SetEnd(GraphAndBuilders::graph(b), ret_);
    let msig = CallDescriptor::GetMachineSignature(call_descriptor, zone);
    let cdesc = Linkage::GetSimplifiedCDescriptor(
        zone,
        msig,
        Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
        Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
    );
    DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
        isolate,
        c"wrapper".as_ptr(),
        cdesc,
        GraphAndBuilders::graph(caller),
        std::ptr::null_mut::<Schedule>(),
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgsBuffer<CType> {
    pub count_: i32,
    pub seed_: i32,
    pub input: [CType; local_kMaxParamCount_bea8b as usize],
    pub output: CType,
}

pub const local_kMaxParamCount_bea8b: i32 = 64;

impl ArgsBuffer<f64> {
    #[inline]
    pub unsafe fn local_ctor_i32_i32_05eb1(this: *mut Self, count: i32, seed: i32) {
        (*this).count_ = count;
        (*this).seed_ = seed;
        // initialize the buffer with "seed 0"
        (*this).seed_ = 0;
        Self::local_Mutate_5a537(this);
        (*this).seed_ = seed;
    }

    #[inline]
    pub unsafe fn local_MachTypes_14646() -> *mut MachineType {
        let t = MachineTypeForC_f64();
        if ArgsBuffer_f64_MachTypes_kTypes_guard.begin() {
            *ArgsBuffer_f64_MachTypes_kTypes.p() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            ArgsBuffer_f64_MachTypes_kTypes_guard.end();
        }
        ArgsBuffer_f64_MachTypes_kTypes.p() as *mut MachineType
    }

    #[inline]
    pub unsafe fn MakeConstant_f64(this: *mut Self, raw: *mut RawMachineAssembler, value: f64) -> *mut Node {
        RawMachineAssembler::Float64Constant(raw, value)
    }

    #[inline]
    pub unsafe fn local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_3566b(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        base: *mut Node,
        index: i32,
    ) -> *mut Node {
        let offset = RawMachineAssembler::Int32Constant(raw, index.wrapping_mul(size_of::<f64>() as i32));
        RawMachineAssembler::Load_Node_ptr(raw, MachineTypeForC_f64(), base, offset)
    }

    #[inline]
    pub unsafe fn local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_c5773(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        value: *mut Node,
    ) -> *mut Node {
        let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::Int32Constant(raw, 0);
        RawMachineAssembler::Store_Node_ptr(
            raw,
            MachineTypeForC_f64().representation(),
            base,
            offset,
            value,
            kNoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn local_Mutate_5a537(this: *mut Self) {
        let base: f64 = -111.25 * (*this).seed_ as f64;
        let mut j: i32 = 0;
        while j < (*this).count_ && j < local_kMaxParamCount_bea8b {
            *(&raw mut (*this).input as *mut f64).offset(j as isize) =
                256.0 + base + j as f64 + (*this).seed_.wrapping_mul(13) as f64;
            j = j.wrapping_add(1);
        }
        (*this).output = f64::NAN;
        (*this).seed_ = (*this).seed_.wrapping_add(1);
    }
}

impl ArgsBuffer<f32> {
    #[inline]
    pub unsafe fn local_ctor_i32_i32_c3c31(this: *mut Self, count: i32, seed: i32) {
        (*this).count_ = count;
        (*this).seed_ = seed;
        // initialize the buffer with "seed 0"
        (*this).seed_ = 0;
        Self::local_Mutate_c6ba9(this);
        (*this).seed_ = seed;
    }

    #[inline]
    pub unsafe fn local_MachTypes_ad987() -> *mut MachineType {
        let t = MachineTypeForC_f32();
        if ArgsBuffer_f32_MachTypes_kTypes_guard.begin() {
            *ArgsBuffer_f32_MachTypes_kTypes.p() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            ArgsBuffer_f32_MachTypes_kTypes_guard.end();
        }
        ArgsBuffer_f32_MachTypes_kTypes.p() as *mut MachineType
    }

    #[inline]
    pub unsafe fn MakeConstant(this: *mut Self, raw: *mut RawMachineAssembler, value: f32) -> *mut Node {
        RawMachineAssembler::Float32Constant(raw, value)
    }

    #[inline]
    pub unsafe fn local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_8cbe1(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        base: *mut Node,
        index: i32,
    ) -> *mut Node {
        let offset = RawMachineAssembler::Int32Constant(raw, index.wrapping_mul(size_of::<f32>() as i32));
        RawMachineAssembler::Load_Node_ptr(raw, MachineTypeForC_f32(), base, offset)
    }

    #[inline]
    pub unsafe fn local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_d1199(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        value: *mut Node,
    ) -> *mut Node {
        let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::Int32Constant(raw, 0);
        RawMachineAssembler::Store_Node_ptr(
            raw,
            MachineTypeForC_f32().representation(),
            base,
            offset,
            value,
            kNoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn local_Mutate_c6ba9(this: *mut Self) {
        let base: f64 = -33.25 * (*this).seed_ as f64;
        let mut j: i32 = 0;
        while j < (*this).count_ && j < local_kMaxParamCount_bea8b {
            *(&raw mut (*this).input as *mut f32).offset(j as isize) =
                (256.0 + base + j as f64 + (*this).seed_.wrapping_mul(13) as f64) as f32;
            j = j.wrapping_add(1);
        }
        (*this).output = f32::NAN;
        (*this).seed_ = (*this).seed_.wrapping_add(1);
    }
}

impl ArgsBuffer<i32> {
    #[inline]
    pub unsafe fn local_ctor_i32_i32_32b6d(this: *mut Self, count: i32, seed: i32) {
        (*this).count_ = count;
        (*this).seed_ = seed;
        // initialize the buffer with "seed 0"
        (*this).seed_ = 0;
        Self::local_Mutate_a0d48(this);
        (*this).seed_ = seed;
    }

    #[inline]
    pub unsafe fn MakeConstant_i32(this: *mut Self, raw: *mut RawMachineAssembler, value: i32) -> *mut Node {
        RawMachineAssembler::Int32Constant(raw, value)
    }

    #[inline]
    pub unsafe fn local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_db05b(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        base: *mut Node,
        index: i32,
    ) -> *mut Node {
        let offset = RawMachineAssembler::Int32Constant(raw, index.wrapping_mul(size_of::<i32>() as i32));
        RawMachineAssembler::Load_Node_ptr(raw, MachineTypeForC_i32(), base, offset)
    }

    #[inline]
    pub unsafe fn local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_a664c(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        value: *mut Node,
    ) -> *mut Node {
        let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::Int32Constant(raw, 0);
        RawMachineAssembler::Store_Node_ptr(
            raw,
            MachineTypeForC_i32().representation(),
            base,
            offset,
            value,
            kNoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn local_Mutate_a0d48(this: *mut Self) {
        let base: u32 = 1111111111u32.wrapping_mul((*this).seed_ as u32);
        let mut j: i32 = 0;
        while j < (*this).count_ && j < local_kMaxParamCount_bea8b {
            *(&raw mut (*this).input as *mut i32).offset(j as isize) =
                256u32.wrapping_add(base).wrapping_add(j as u32).wrapping_add((*this).seed_.wrapping_mul(13) as u32)
                    as i32;
            j = j.wrapping_add(1);
        }
        (*this).output = -1;
        (*this).seed_ = (*this).seed_.wrapping_add(1);
    }
}

impl ArgsBuffer<isize> {
    #[inline]
    pub unsafe fn local_ctor_i32_i32_da778(this: *mut Self, count: i32, seed: i32) {
        (*this).count_ = count;
        (*this).seed_ = seed;
        // initialize the buffer with "seed 0"
        (*this).seed_ = 0;
        Self::local_Mutate_39e59(this);
        (*this).seed_ = seed;
    }

    #[inline]
    pub unsafe fn local_MachTypes_9b10e() -> *mut MachineType {
        let t = MachineTypeForC_isize();
        if ArgsBuffer_isize_MachTypes_kTypes_guard.begin() {
            *ArgsBuffer_isize_MachTypes_kTypes.p() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            ArgsBuffer_isize_MachTypes_kTypes_guard.end();
        }
        ArgsBuffer_isize_MachTypes_kTypes.p() as *mut MachineType
    }

    #[inline]
    pub unsafe fn MakeConstant_isize(this: *mut Self, raw: *mut RawMachineAssembler, value: isize) -> *mut Node {
        RawMachineAssembler::Int64Constant(raw, value)
    }

    #[inline]
    pub unsafe fn local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_30920(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        base: *mut Node,
        index: i32,
    ) -> *mut Node {
        let offset = RawMachineAssembler::Int32Constant(raw, index.wrapping_mul(size_of::<isize>() as i32));
        RawMachineAssembler::Load_Node_ptr(raw, MachineTypeForC_isize(), base, offset)
    }

    #[inline]
    pub unsafe fn local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_a5464(
        this: *mut Self,
        raw: *mut RawMachineAssembler,
        value: *mut Node,
    ) -> *mut Node {
        let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::Int32Constant(raw, 0);
        RawMachineAssembler::Store_Node_ptr(
            raw,
            MachineTypeForC_isize().representation(),
            base,
            offset,
            value,
            kNoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn local_Mutate_39e59(this: *mut Self) {
        let base = 11111111111111111u64.wrapping_mul((*this).seed_ as u64) as usize;
        let mut j: i32 = 0;
        while j < (*this).count_ && j < local_kMaxParamCount_bea8b {
            *(&raw mut (*this).input as *mut isize).offset(j as isize) = 256usize
                .wrapping_add(base)
                .wrapping_add(j as usize)
                .wrapping_add((*this).seed_.wrapping_mul(13) as usize)
                as isize;
            j = j.wrapping_add(1);
        }
        (*this).output = -1;
        (*this).seed_ = (*this).seed_.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgsBuffer_Sig<CType> {
    pub base: Signature<MachineType>,
    pub _of: std::marker::PhantomData<CType>,
}

impl ArgsBuffer_Sig<f64> {
    #[inline]
    pub unsafe fn local_new_i32_46343(param_count: i32) -> Self {
        let this = Self {
            base: Signature::<MachineType>::new(1, param_count as usize, ArgsBuffer::<f64>::local_MachTypes_14646()),
            _of: std::marker::PhantomData,
        };
        let _cmp = CmpGEImpl_i32_i32(local_kMaxParamCount_bea8b, param_count);
        rt::check!(_cmp, V8_Fatal, c"kMaxParamCount >= param_count");
        this
    }
}

impl ArgsBuffer_Sig<f32> {
    #[inline]
    pub unsafe fn local_new_i32_ee1fe(param_count: i32) -> Self {
        let this = Self {
            base: Signature::<MachineType>::new(1, param_count as usize, ArgsBuffer::<f32>::local_MachTypes_ad987()),
            _of: std::marker::PhantomData,
        };
        let _cmp = CmpGEImpl_i32_i32(local_kMaxParamCount_bea8b, param_count);
        rt::check!(_cmp, V8_Fatal, c"kMaxParamCount >= param_count");
        this
    }
}

impl ArgsBuffer_Sig<isize> {
    #[inline]
    pub unsafe fn local_new_i32_73d71(param_count: i32) -> Self {
        let this = Self {
            base: Signature::<MachineType>::new(1, param_count as usize, ArgsBuffer::<isize>::local_MachTypes_9b10e()),
            _of: std::marker::PhantomData,
        };
        let _cmp = CmpGEImpl_i32_i32(local_kMaxParamCount_bea8b, param_count);
        rt::check!(_cmp, V8_Fatal, c"kMaxParamCount >= param_count");
        this
    }
}

pub static ArgsBuffer_f32_MachTypes_kTypes: rt::Global<[MachineType; (local_kMaxParamCount_bea8b + 1) as usize]> =
    rt::Global::zeroed();

pub static ArgsBuffer_f64_MachTypes_kTypes: rt::Global<[MachineType; (local_kMaxParamCount_bea8b + 1) as usize]> =
    rt::Global::zeroed();

pub static ArgsBuffer_isize_MachTypes_kTypes: rt::Global<[MachineType; (local_kMaxParamCount_bea8b + 1) as usize]> =
    rt::Global::zeroed();

pub static ArgsBuffer_f64_MachTypes_kTypes_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static ArgsBuffer_f32_MachTypes_kTypes_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static ArgsBuffer_isize_MachTypes_kTypes_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn ParamCount(call_descriptor: *mut CallDescriptor) -> i32 {
    CallDescriptor::ParameterCount(call_descriptor) as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Computer<CType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CType>,
}

impl Computer<f64> {
    #[inline]
    pub unsafe fn local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_2e35f(
        isolate: *mut Isolate,
        desc: *mut CallDescriptor,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut f64) -> f64>,
        seed: i32,
    ) {
        let num_params = ParamCount(desc);
        let _cmp = CmpLEImpl_i32_i32(num_params, local_kMaxParamCount_34b8c);
        rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParamCount");
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle<Code> = {
            // Build the graph for the computation.
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
            let _zone = rt::guard(zone);
            rt::local!(graph, TFGraph);
            TFGraph::ctor(graph, zone);
            rt::local!(raw, RawMachineAssembler);
            RawMachineAssembler::ctor(
                raw,
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::kNoFlags,
                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
            );
            rt::known(build)(desc, raw);
            CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(raw))
        };
        rt::local!(csig, CSignatureOf_i32);
        CSignatureOf_i32::ctor(csig);
        rt::local!(io, ArgsBuffer<f64>);
        ArgsBuffer::<f64>::local_ctor_i32_i32_05eb1(io, num_params, seed);
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_2 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v_1 = input_count;
                input_count = v_1.wrapping_add(1);
                *inputs.offset(v_1 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize) = ArgsBuffer::<f64>::MakeConstant_f64(
                        io,
                        raw,
                        *(&raw mut (*io).input as *mut f64).offset(i as isize),
                    );
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<f64>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_c5773(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            let expected: f64 = rt::known(compute)(desc, &raw mut (*io).input as *mut f64);
            let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
            rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
            let _cmp = CmpEQImpl_f64_f64(expected, (*io).output);
            rt::check!(_cmp, V8_Fatal, c"expected == io.output");
        }
        {
            // buffer mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that loads from {input}.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_3 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*io).input as *mut rt::c_void);
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, (local_kMaxParamCount_34b8c + 1) as usize);
                let mut input_count: i32 = 0;
                let v_3 = input_count;
                input_count = v_3.wrapping_add(1);
                *inputs.offset(v_3 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_4 = input_count;
                        input_count = v_4.wrapping_add(1);
                        v_4
                    } as isize) =
                        ArgsBuffer::<f64>::local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_3566b(io, raw, base, i);
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<f64>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_c5773(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            for _ in 0..5i32 {
                let expected: f64 = rt::known(compute)(desc, &raw mut (*io).input as *mut f64);
                let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
                rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
                let _cmp = CmpEQImpl_f64_f64(expected, (*io).output);
                rt::check!(_cmp, V8_Fatal, c"expected == io.output");
                ArgsBuffer::<f64>::local_Mutate_5a537(io);
            }
        }
    }
}

impl Computer<f32> {
    #[inline]
    pub unsafe fn local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_15f76(
        isolate: *mut Isolate,
        desc: *mut CallDescriptor,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut f32) -> f32>,
        seed: i32,
    ) {
        let num_params = ParamCount(desc);
        let _cmp = CmpLEImpl_i32_i32(num_params, local_kMaxParamCount_34b8c);
        rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParamCount");
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle<Code> = {
            // Build the graph for the computation.
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
            let _zone = rt::guard(zone);
            rt::local!(graph, TFGraph);
            TFGraph::ctor(graph, zone);
            rt::local!(raw, RawMachineAssembler);
            RawMachineAssembler::ctor(
                raw,
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::kNoFlags,
                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
            );
            rt::known(build)(desc, raw);
            CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(raw))
        };
        rt::local!(csig, CSignatureOf_i32);
        CSignatureOf_i32::ctor(csig);
        rt::local!(io, ArgsBuffer<f32>);
        ArgsBuffer::<f32>::local_ctor_i32_i32_c3c31(io, num_params, seed);
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_2 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v_1 = input_count;
                input_count = v_1.wrapping_add(1);
                *inputs.offset(v_1 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize) = ArgsBuffer::<f32>::MakeConstant(
                        io,
                        raw,
                        *(&raw mut (*io).input as *mut f32).offset(i as isize),
                    );
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<f32>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_d1199(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            let expected: f32 = rt::known(compute)(desc, &raw mut (*io).input as *mut f32);
            let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
            rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
            let _cmp = CmpEQImpl_f32_f32(expected, (*io).output);
            rt::check!(_cmp, V8_Fatal, c"expected == io.output");
        }
        {
            // buffer mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that loads from {input}.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_3 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*io).input as *mut rt::c_void);
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, (local_kMaxParamCount_34b8c + 1) as usize);
                let mut input_count: i32 = 0;
                let v_3 = input_count;
                input_count = v_3.wrapping_add(1);
                *inputs.offset(v_3 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_4 = input_count;
                        input_count = v_4.wrapping_add(1);
                        v_4
                    } as isize) =
                        ArgsBuffer::<f32>::local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_8cbe1(io, raw, base, i);
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<f32>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_d1199(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            for _ in 0..5i32 {
                let expected: f32 = rt::known(compute)(desc, &raw mut (*io).input as *mut f32);
                let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
                rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
                let _cmp = CmpEQImpl_f32_f32(expected, (*io).output);
                rt::check!(_cmp, V8_Fatal, c"expected == io.output");
                ArgsBuffer::<f32>::local_Mutate_c6ba9(io);
            }
        }
    }
}

impl Computer<i32> {
    #[inline]
    pub unsafe fn local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_1e1ca(
        isolate: *mut Isolate,
        desc: *mut CallDescriptor,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut i32) -> i32>,
        seed: i32,
    ) {
        let num_params = ParamCount(desc);
        let _cmp = CmpLEImpl_i32_i32(num_params, local_kMaxParamCount_34b8c);
        rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParamCount");
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle<Code> = {
            // Build the graph for the computation.
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
            let _zone = rt::guard(zone);
            rt::local!(graph, TFGraph);
            TFGraph::ctor(graph, zone);
            rt::local!(raw, RawMachineAssembler);
            RawMachineAssembler::ctor(
                raw,
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::kNoFlags,
                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
            );
            rt::known(build)(desc, raw);
            CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(raw))
        };
        rt::local!(csig, CSignatureOf_i32);
        CSignatureOf_i32::ctor(csig);
        rt::local!(io, ArgsBuffer<i32>);
        ArgsBuffer::<i32>::local_ctor_i32_i32_32b6d(io, num_params, seed);
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_2 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v_1 = input_count;
                input_count = v_1.wrapping_add(1);
                *inputs.offset(v_1 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize) = ArgsBuffer::<i32>::MakeConstant_i32(
                        io,
                        raw,
                        *(&raw mut (*io).input as *mut i32).offset(i as isize),
                    );
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<i32>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_a664c(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            let expected: i32 = rt::known(compute)(desc, &raw mut (*io).input as *mut i32);
            let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
            rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, (*io).output);
            rt::check!(_cmp, V8_Fatal, c"expected == io.output");
        }
        {
            // buffer mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that loads from {input}.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_3 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*io).input as *mut rt::c_void);
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, (local_kMaxParamCount_34b8c + 1) as usize);
                let mut input_count: i32 = 0;
                let v_3 = input_count;
                input_count = v_3.wrapping_add(1);
                *inputs.offset(v_3 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_4 = input_count;
                        input_count = v_4.wrapping_add(1);
                        v_4
                    } as isize) =
                        ArgsBuffer::<i32>::local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_db05b(io, raw, base, i);
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<i32>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_a664c(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            for _ in 0..5i32 {
                let expected: i32 = rt::known(compute)(desc, &raw mut (*io).input as *mut i32);
                let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
                rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, (*io).output);
                rt::check!(_cmp, V8_Fatal, c"expected == io.output");
                ArgsBuffer::<i32>::local_Mutate_a0d48(io);
            }
        }
    }
}

impl Computer<isize> {
    #[inline]
    pub unsafe fn local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_a71e7(
        isolate: *mut Isolate,
        desc: *mut CallDescriptor,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut isize) -> isize>,
        seed: i32,
    ) {
        let num_params = ParamCount(desc);
        let _cmp = CmpLEImpl_i32_i32(num_params, local_kMaxParamCount_34b8c);
        rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParamCount");
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle<Code> = {
            // Build the graph for the computation.
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
            let _zone = rt::guard(zone);
            rt::local!(graph, TFGraph);
            TFGraph::ctor(graph, zone);
            rt::local!(raw, RawMachineAssembler);
            RawMachineAssembler::ctor(
                raw,
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::kNoFlags,
                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
            );
            rt::known(build)(desc, raw);
            CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(raw))
        };
        rt::local!(csig, CSignatureOf_i32);
        CSignatureOf_i32::ctor(csig);
        rt::local!(io, ArgsBuffer<isize>);
        ArgsBuffer::<isize>::local_ctor_i32_i32_da778(io, num_params, seed);
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_2 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v_1 = input_count;
                input_count = v_1.wrapping_add(1);
                *inputs.offset(v_1 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize) = ArgsBuffer::<isize>::MakeConstant_isize(
                        io,
                        raw,
                        *(&raw mut (*io).input as *mut isize).offset(i as isize),
                    );
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<isize>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_a5464(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            let expected: isize = rt::known(compute)(desc, &raw mut (*io).input as *mut isize);
            let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
            rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
            let _cmp = CmpEQImpl_isize_isize(expected, (*io).output);
            rt::check!(_cmp, V8_Fatal, c"expected == io.output");
        }
        {
            // buffer mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that loads from {input}.
                rt::local!(zone, Zone);
                Zone::ctor(zone, Isolate::allocator(isolate), c"Run".as_ptr());
                let _zone_3 = rt::guard(zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let base = RawMachineAssembler::PointerConstant(raw, &raw mut (*io).input as *mut rt::c_void);
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
                let inputs = Zone::AllocateArray::<*mut Node>(zone, (local_kMaxParamCount_34b8c + 1) as usize);
                let mut input_count: i32 = 0;
                let v_3 = input_count;
                input_count = v_3.wrapping_add(1);
                *inputs.offset(v_3 as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_4 = input_count;
                        input_count = v_4.wrapping_add(1);
                        v_4
                    } as isize) = ArgsBuffer::<isize>::local_LoadInput_RawMachineAssembler_ptr_Node_ptr_i32_30920(
                        io, raw, base, i,
                    );
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                ArgsBuffer::<isize>::local_StoreOutput_RawMachineAssembler_ptr_Node_ptr_a5464(io, raw, call);
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, seed));
                DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Compute-wrapper".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ))
            };
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            // Run the code, checking it against the reference.
            for _ in 0..5i32 {
                let expected: isize = rt::known(compute)(desc, &raw mut (*io).input as *mut isize);
                let check_seed = CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(seed, check_seed);
                rt::check!(_cmp, V8_Fatal, c"seed == check_seed");
                let _cmp = CmpEQImpl_isize_isize(expected, (*io).output);
                rt::check!(_cmp, V8_Fatal, c"expected == io.output");
                ArgsBuffer::<isize>::local_Mutate_39e59(io);
            }
        }
    }
}

pub unsafe fn TestInt32Sub(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"TestInt32Sub".as_ptr());
    let _zone = rt::guard(zone);
    rt::local!(inner, GraphAndBuilders);
    GraphAndBuilders::ctor(inner, zone);
    // Build the add function.
    let b = inner;
    let start =
        TFGraph::NewNode(GraphAndBuilders::graph(b), CommonOperatorBuilder::Start(GraphAndBuilders::common(b), 5));
    TFGraph::SetStart(GraphAndBuilders::graph(b), start);
    let p0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Parameter(GraphAndBuilders::common(b), 0, std::ptr::null::<i8>()),
        start,
    );
    let p1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Parameter(GraphAndBuilders::common(b), 1, std::ptr::null::<i8>()),
        start,
    );
    let add = TFGraph::NewNode_Node_ptr_Node_ptr(
        GraphAndBuilders::graph(b),
        MachineOperatorBuilder::Int32Sub(GraphAndBuilders::machine(b)),
        p0,
        p1,
    );
    let zero = TFGraph::NewNode(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Int32Constant(GraphAndBuilders::common(b), 0),
    );
    let ret_ = TFGraph::NewNode_Node_ptr_7d0a(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::Return(GraphAndBuilders::common(b), 1),
        zero,
        add,
        start,
        start,
    );
    TFGraph::SetEnd(GraphAndBuilders::graph(b), ret_);
    let inner_code = CompileGraph(
        isolate,
        c"Int32Sub".as_ptr(),
        desc,
        GraphAndBuilders::graph(inner),
        std::ptr::null_mut::<Schedule>(),
    );
    let wrapper = WrapWithCFunction(isolate, inner_code, desc);
    let msig = CallDescriptor::GetMachineSignature(desc, zone);
    rt::local!(runnable, CodeRunner_i32);
    CodeRunner_i32::ctor(
        runnable,
        isolate,
        wrapper,
        CSignature::FromMachine(zone, msig) as *mut Signature<MachineType>,
    );
    let range_1 = ValueHelper::int32_vector();
    for i in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::int32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = i.wrapping_sub(j);
            let result = CallHelper::<i32>::Call_i32_i32(runnable as *mut CallHelper<i32>, i, j);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, result);
            rt::check!(_cmp, V8_Fatal, c"expected == result");
        }
    }
}

pub unsafe fn CopyTwentyInt32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let kNumParams: i32 = 20;
    rt::local!(input, [i32; 20]);
    rt::local!(output, [i32; 20]);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let inner: Handle<Code> = {
        // Writes all parameters into the output buffer.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"CopyTwentyInt32".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(graph, TFGraph);
        TFGraph::ctor(graph, zone);
        rt::local!(raw, RawMachineAssembler);
        RawMachineAssembler::ctor(
            raw,
            isolate,
            graph,
            desc,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        let base = RawMachineAssembler::PointerConstant(raw, output as *mut rt::c_void);
        for i in 0..kNumParams {
            let offset = RawMachineAssembler::Int32Constant(raw, i.wrapping_mul(size_of::<i32>() as i32));
            RawMachineAssembler::Store_Node_ptr(
                raw,
                machine_representation::kWord32,
                base,
                offset,
                RawMachineAssembler::Parameter(raw, i as usize),
                kNoWriteBarrier,
            );
        }
        RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, 42));
        CompileGraph(isolate, c"CopyTwentyInt32".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(raw))
    };
    rt::local!(csig, CSignatureOf_i32);
    CSignatureOf_i32::ctor(csig);
    let wrapper: DirectHandle<Code> = {
        // Loads parameters from the input buffer and calls the above code.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"CopyTwentyInt32".as_ptr());
        let _zone_2 = rt::guard(zone);
        rt::local!(graph, TFGraph);
        TFGraph::ctor(graph, zone);
        let cdesc = Linkage::GetSimplifiedCDescriptor(
            zone,
            &raw const (*csig).base.base,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        rt::local!(raw, RawMachineAssembler);
        RawMachineAssembler::ctor(
            raw,
            isolate,
            graph,
            cdesc,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        let base = RawMachineAssembler::PointerConstant(raw, input as *mut rt::c_void);
        let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
        let inputs = Zone::AllocateArray::<*mut Node>(zone, JSParameterCount(kNumParams) as usize);
        let mut input_count: i32 = 0;
        let v_1 = input_count;
        input_count = v_1.wrapping_add(1);
        *inputs.offset(v_1 as isize) = target;
        for i in 0..kNumParams {
            let offset = RawMachineAssembler::Int32Constant(raw, i.wrapping_mul(size_of::<i32>() as i32));
            *inputs.offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize) = RawMachineAssembler::Load_Node_ptr(raw, MachineType::Int32(), base, offset);
        }
        let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
        RawMachineAssembler::Return(raw, call);
        DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
            isolate,
            c"CopyTwentyInt32-wrapper".as_ptr(),
            cdesc,
            graph,
            RawMachineAssembler::ExportForTest(raw),
        ))
    };
    rt::local!(runnable, CodeRunner_i32);
    CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
    // Run the code, checking it correctly implements the memcpy.
    for i in 0..5i32 {
        let base: u32 = 1111111111u32.wrapping_mul(i as u32);
        for j in 0..kNumParams {
            *(input as *mut i32).offset(j as isize) = (base as i32).wrapping_add(13i32.wrapping_mul(j));
        }
        rt::memset_inline(output as *mut rt::c_void, 0i32, size_of::<[i32; 20]>());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            42,
            CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == runnable.Call()");
        for j in 0..kNumParams {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *(input as *mut i32).offset(j as isize),
                *(output as *mut i32).offset(j as isize),
            );
            rt::check!(_cmp, V8_Fatal, c"input[j] == output[j]");
        }
    }
}

pub unsafe fn Test_RunInt32SubWithRet(isolate: *mut Isolate, retreg: i32) {
    let mut sig = Int32Signature::new(2);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_RunInt32SubWithRet".as_ptr());
    let _zone = rt::guard(zone);
    let mut pairs = RegisterPairs::new();
    while Pairs::More(&raw mut pairs.base) {
        let mut parray = rt::room!([i32; 2]);
        let mut rarray: [i32; 1] = [retreg];
        Pairs::Next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
        rt::local!(params, Allocator);
        Allocator::ctor(params, &raw mut parray as *mut i32, 2, std::ptr::null_mut::<i32>(), 0);
        let _params = rt::guard(params);
        rt::local!(rets, Allocator);
        Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
        let _rets = rt::guard(rets);
        let mut config = RegisterConfig::new(params, rets);
        TestInt32Sub(
            isolate,
            RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>),
        );
    }
}

pub unsafe fn Run_Computation_f64(
    isolate: *mut Isolate,
    desc: *mut CallDescriptor,
    build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
    compute: Option<unsafe fn(*mut CallDescriptor, *mut f64) -> f64>,
    seed: i32,
) {
    Computer::<f64>::local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_2e35f(isolate, desc, build, compute, seed);
}

pub unsafe fn Run_Computation_f32(
    isolate: *mut Isolate,
    desc: *mut CallDescriptor,
    build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
    compute: Option<unsafe fn(*mut CallDescriptor, *mut f32) -> f32>,
    seed: i32,
) {
    Computer::<f32>::local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_15f76(isolate, desc, build, compute, seed);
}

pub unsafe fn Run_Computation_i32(
    isolate: *mut Isolate,
    desc: *mut CallDescriptor,
    build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
    compute: Option<unsafe fn(*mut CallDescriptor, *mut i32) -> i32>,
    seed: i32,
) {
    Computer::<i32>::local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_1e1ca(isolate, desc, build, compute, seed);
}

pub unsafe fn Run_Computation_isize(
    isolate: *mut Isolate,
    desc: *mut CallDescriptor,
    build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
    compute: Option<unsafe fn(*mut CallDescriptor, *mut isize) -> isize>,
    seed: i32,
) {
    Computer::<isize>::local_Run_Isolate_ptr_CallDescriptor_ptr_fn_fn_i32_a71e7(isolate, desc, build, compute, seed);
}

pub static coeff: rt::Global<[u32; 31]> = rt::Global::new([
    1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103, 107,
    109, 113,
]);

pub unsafe fn Build_Int32_WeightedSum(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    let mut result = RawMachineAssembler::Int32Constant(raw, 0);
    let mut i: i32 = 0;
    while i < ParamCount(desc) {
        let term = RawMachineAssembler::Int32Mul(
            raw,
            RawMachineAssembler::Parameter(raw, i as usize),
            RawMachineAssembler::Int32Constant(raw, *(coeff.p() as *mut u32).offset(i as isize) as i32),
        );
        result = RawMachineAssembler::Int32Add(raw, result, term);
        i = i.wrapping_add(1);
    }
    RawMachineAssembler::Return(raw, result);
}

pub unsafe fn Compute_Int32_WeightedSum(desc: *mut CallDescriptor, input: *mut i32) -> i32 {
    let mut result: u32 = 0;
    for i in 0..ParamCount(desc) {
        result = result
            .wrapping_add((*input.offset(i as isize) as u32).wrapping_mul(*(coeff.p() as *mut u32).offset(i as isize)));
    }
    result as i32
}

pub unsafe fn Test_Int32_WeightedSum_of_size(isolate: *mut Isolate, count: i32) {
    let mut sig = Int32Signature::new(count);
    for p0 in 0..kNumRegisters as i32 {
        if RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), p0) {
            rt::local!(allocator, AccountingAllocator);
            AccountingAllocator::ctor(allocator);
            let _allocator = rt::guard(allocator);
            rt::local!(zone, Zone);
            Zone::ctor(zone, allocator, c"Test_Int32_WeightedSum_of_size".as_ptr());
            let _zone = rt::guard(zone);
            let mut parray: [i32; 1] = [p0];
            let mut rarray: [i32; 1] =
                [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
            rt::local!(params, Allocator);
            Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
            let _params = rt::guard(params);
            rt::local!(rets, Allocator);
            Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
            let _rets = rt::guard(rets);
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            Run_Computation_i32(
                isolate,
                desc,
                Some(Build_Int32_WeightedSum),
                Some(Compute_Int32_WeightedSum),
                257i32.wrapping_add(count),
            );
        }
    }
}

pub unsafe fn Build_Select_0(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 0));
}

pub unsafe fn Build_Select_11(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 11));
}

pub unsafe fn Build_Select_15(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 15));
}

pub unsafe fn Build_Select_19(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 19));
}

pub unsafe fn Build_Select_1(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 1));
}

pub unsafe fn Build_Select_2(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 2));
}

pub unsafe fn Build_Select_3(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 3));
}

pub unsafe fn Build_Select_45(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 45));
}

pub unsafe fn Build_Select_4(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 4));
}

pub unsafe fn Build_Select_5(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 5));
}

pub unsafe fn Build_Select_62(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 62));
}

pub unsafe fn Build_Select_63(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 63));
}

pub unsafe fn Build_Select_6(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, 6));
}

pub unsafe fn Compute_Select_f64_0(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(0) }

pub unsafe fn Compute_Select_f64_1(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(1) }

pub unsafe fn Compute_Select_f64_2(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(2) }

pub unsafe fn Compute_Select_f64_3(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(3) }

pub unsafe fn Compute_Select_f64_4(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(4) }

pub unsafe fn Compute_Select_f64_5(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(5) }

pub unsafe fn Compute_Select_f32_0(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(0) }

pub unsafe fn Compute_Select_f32_1(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(1) }

pub unsafe fn Compute_Select_f32_2(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(2) }

pub unsafe fn Compute_Select_f32_3(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(3) }

pub unsafe fn Compute_Select_f32_4(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(4) }

pub unsafe fn Compute_Select_f32_5(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(5) }

pub unsafe fn Compute_Select_i32_0(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(0) }

pub unsafe fn Compute_Select_i32_11(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(11) }

pub unsafe fn Compute_Select_i32_15(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(15) }

pub unsafe fn Compute_Select_i32_19(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(19) }

pub unsafe fn Compute_Select_i32_1(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(1) }

pub unsafe fn Compute_Select_i32_2(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(2) }

pub unsafe fn Compute_Select_i32_3(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(3) }

pub unsafe fn Compute_Select_i32_45(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(45) }

pub unsafe fn Compute_Select_i32_4(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(4) }

pub unsafe fn Compute_Select_i32_5(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(5) }

pub unsafe fn Compute_Select_i32_62(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(62) }

pub unsafe fn Compute_Select_i32_63(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(63) }

pub unsafe fn Compute_Select_i32_6(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(6) }

pub unsafe fn Compute_Select_isize_0(desc: *mut CallDescriptor, inputs: *mut isize) -> isize { *inputs.add(0) }

pub unsafe fn Compute_Select_isize_1(desc: *mut CallDescriptor, inputs: *mut isize) -> isize { *inputs.add(1) }

pub unsafe fn RunSelect_f64_0(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 0 {
        return;
    }
    Run_Computation_f64(
        isolate,
        desc,
        Some(Build_Select_0),
        Some(Compute_Select_f64_0),
        (1044 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn RunSelect_f64_1(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 1 {
        return;
    }
    Run_Computation_f64(
        isolate,
        desc,
        Some(Build_Select_1),
        Some(Compute_Select_f64_1),
        (1044 + 1 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn RunSelect_f64_2(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 2 {
        return;
    }
    Run_Computation_f64(
        isolate,
        desc,
        Some(Build_Select_2),
        Some(Compute_Select_f64_2),
        (1044 + 2 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn RunSelect_f64_3(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 3 {
        return;
    }
    Run_Computation_f64(
        isolate,
        desc,
        Some(Build_Select_3),
        Some(Compute_Select_f64_3),
        (1044 + 3 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn RunSelect_f64_4(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 4 {
        return;
    }
    Run_Computation_f64(
        isolate,
        desc,
        Some(Build_Select_4),
        Some(Compute_Select_f64_4),
        (1044 + 4 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn RunSelect_f64_5(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 5 {
        return;
    }
    Run_Computation_f64(
        isolate,
        desc,
        Some(Build_Select_5),
        Some(Compute_Select_f64_5),
        (1044 + 5 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn RunSelect_f32_0(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 0 {
        return;
    }
    Run_Computation_f32(
        isolate,
        desc,
        Some(Build_Select_0),
        Some(Compute_Select_f32_0),
        (1044 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn RunSelect_f32_1(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 1 {
        return;
    }
    Run_Computation_f32(
        isolate,
        desc,
        Some(Build_Select_1),
        Some(Compute_Select_f32_1),
        (1044 + 1 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn RunSelect_f32_2(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 2 {
        return;
    }
    Run_Computation_f32(
        isolate,
        desc,
        Some(Build_Select_2),
        Some(Compute_Select_f32_2),
        (1044 + 2 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn RunSelect_f32_3(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 3 {
        return;
    }
    Run_Computation_f32(
        isolate,
        desc,
        Some(Build_Select_3),
        Some(Compute_Select_f32_3),
        (1044 + 3 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn RunSelect_f32_4(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 4 {
        return;
    }
    Run_Computation_f32(
        isolate,
        desc,
        Some(Build_Select_4),
        Some(Compute_Select_f32_4),
        (1044 + 4 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn RunSelect_f32_5(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 5 {
        return;
    }
    Run_Computation_f32(
        isolate,
        desc,
        Some(Build_Select_5),
        Some(Compute_Select_f32_5),
        (1044 + 5 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_0(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 0 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_0),
        Some(Compute_Select_i32_0),
        (1044 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_11(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 11 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_11),
        Some(Compute_Select_i32_11),
        (1044 + 11 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_15(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 15 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_15),
        Some(Compute_Select_i32_15),
        (1044 + 15 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_19(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 19 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_19),
        Some(Compute_Select_i32_19),
        (1044 + 19 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_1(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 1 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_1),
        Some(Compute_Select_i32_1),
        (1044 + 1 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_2(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 2 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_2),
        Some(Compute_Select_i32_2),
        (1044 + 2 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_3(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 3 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_3),
        Some(Compute_Select_i32_3),
        (1044 + 3 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_45(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 45 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_45),
        Some(Compute_Select_i32_45),
        (1044 + 45 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_4(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 4 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_4),
        Some(Compute_Select_i32_4),
        (1044 + 4 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_5(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 5 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_5),
        Some(Compute_Select_i32_5),
        (1044 + 5 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_62(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 62 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_62),
        Some(Compute_Select_i32_62),
        (1044 + 62 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_63(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 63 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_63),
        Some(Compute_Select_i32_63),
        (1044 + 63 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_i32_6(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 6 {
        return;
    }
    Run_Computation_i32(
        isolate,
        desc,
        Some(Build_Select_6),
        Some(Compute_Select_i32_6),
        (1044 + 6 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn RunSelect_isize_0(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 0 {
        return;
    }
    Run_Computation_isize(
        isolate,
        desc,
        Some(Build_Select_0),
        Some(Compute_Select_isize_0),
        (1044 + 3 * size_of::<isize>()) as i32,
    );
}

pub unsafe fn RunSelect_isize_1(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = ParamCount(desc);
    if count <= 1 {
        return;
    }
    Run_Computation_isize(
        isolate,
        desc,
        Some(Build_Select_1),
        Some(Compute_Select_isize_1),
        (1044 + 1 + 3 * size_of::<isize>()) as i32,
    );
}

pub unsafe fn Test_Int32_Select_0(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 0 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_0(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_11(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 11 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_11(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_15(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 15 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_15(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_19(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 19 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_19(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_1(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 1 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_1(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_2(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 2 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_2(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_3(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 3 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_3(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_45(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 45 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_45(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_4(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 4 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_4(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_5(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 5 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_5(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_62(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 62 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_62(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_63(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 63 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_63(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Test_Int32_Select_6(isolate: *mut Isolate) {
    let mut parray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(params, Allocator);
    Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _params = rt::guard(params);
    rt::local!(rets, Allocator);
    Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
    let _rets = rt::guard(rets);
    let mut config = RegisterConfig::new(params, rets);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Test_Int32_Select".as_ptr());
    let _zone = rt::guard(zone);
    let mut i: i32 = 6 + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        RunSelect_i32_6(isolate, desc);
        i = i.wrapping_add(1);
    }
}

pub unsafe fn Build_Select_With_Call_f64_0(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    let num_params = ParamCount(desc);
    let _cmp = CmpLEImpl_i32_i32(num_params, local_kMaxParamCount_34b8c);
    rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParamCount");
    let inner: Handle<Code>;
    {
        let isolate = RawMachineAssembler::isolate(raw);
        // Build the actual select.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"Build_Select_With_Call".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(graph, TFGraph);
        TFGraph::ctor(graph, zone);
        rt::local!(r, RawMachineAssembler);
        RawMachineAssembler::ctor(
            r,
            isolate,
            graph,
            desc,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        RawMachineAssembler::Return(r, RawMachineAssembler::Parameter(r, 0));
        inner =
            CompileGraph(isolate, c"Select-indirection".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(r));
        rt::check!(!inner.base.is_null(), V8_Fatal, c"!inner.is_null()");
        rt::check!(IsCode_Tagged_HeapObject(inner.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsCode(*inner)");
    }
    // Build a call to the function that does the select.
    let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
    let inputs = Zone::AllocateArray::<*mut Node>(RawMachineAssembler::zone(raw), num_params.wrapping_add(1) as usize);
    let mut input_count: i32 = 0;
    let v_1 = input_count;
    input_count = v_1.wrapping_add(1);
    *inputs.offset(v_1 as isize) = target;
    for i in 0..num_params {
        *inputs.offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::Parameter(raw, i as usize);
    }
    let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
    RawMachineAssembler::Return(raw, call);
}

pub unsafe fn Build_Select_With_Call_f64_1(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    let num_params = ParamCount(desc);
    let _cmp = CmpLEImpl_i32_i32(num_params, local_kMaxParamCount_34b8c);
    rt::check!(_cmp, V8_Fatal, c"num_params <= kMaxParamCount");
    let inner: Handle<Code>;
    {
        let isolate = RawMachineAssembler::isolate(raw);
        // Build the actual select.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"Build_Select_With_Call".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(graph, TFGraph);
        TFGraph::ctor(graph, zone);
        rt::local!(r, RawMachineAssembler);
        RawMachineAssembler::ctor(
            r,
            isolate,
            graph,
            desc,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        RawMachineAssembler::Return(r, RawMachineAssembler::Parameter(r, 1));
        inner =
            CompileGraph(isolate, c"Select-indirection".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(r));
        rt::check!(!inner.base.is_null(), V8_Fatal, c"!inner.is_null()");
        rt::check!(IsCode_Tagged_HeapObject(inner.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsCode(*inner)");
    }
    // Build a call to the function that does the select.
    let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(inner));
    let inputs = Zone::AllocateArray::<*mut Node>(RawMachineAssembler::zone(raw), num_params.wrapping_add(1) as usize);
    let mut input_count: i32 = 0;
    let v_1 = input_count;
    input_count = v_1.wrapping_add(1);
    *inputs.offset(v_1 as isize) = target;
    for i in 0..num_params {
        *inputs.offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::Parameter(raw, i as usize);
    }
    let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
    RawMachineAssembler::Return(raw, call);
}

pub unsafe fn MixedParamTest(isolate: *mut Isolate, start: i32) {
    if RegisterConfiguration::num_double_registers(RegisterConfiguration::Default_()) < 2 {
        return;
    }
    // Build machine signature
    let params = (MixedParamTest_types.p() as *mut MachineType).offset(start as isize);
    let num_params = (rt::len(MixedParamTest_types.p()) as i32).wrapping_sub(start);
    // Build call descriptor
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(palloc, Allocator);
    Allocator::ctor(palloc, &raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2);
    let _palloc = rt::guard(palloc);
    rt::local!(ralloc, Allocator);
    Allocator::ctor(ralloc, &raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1);
    let _ralloc = rt::guard(ralloc);
    let mut config = RegisterConfig::new(palloc, ralloc);
    for which in 0..num_params {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"MixedParamTest".as_ptr());
        let _zone = rt::guard(zone);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, num_params as usize);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, *params.offset(which as isize));
        for j in 0..num_params {
            SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, *params.offset(j as isize));
        }
        let sig = SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder);
        let desc = RegisterConfig::Create(&raw mut config, zone, sig);
        let select: Handle<Code> = {
            // build the select.
            rt::local!(select_zone, Zone);
            Zone::ctor(select_zone, allocator, c"MixedParamTest".as_ptr());
            let _select_zone = rt::guard(select_zone);
            rt::local!(graph, TFGraph);
            TFGraph::ctor(graph, select_zone);
            rt::local!(raw, RawMachineAssembler);
            RawMachineAssembler::ctor(
                raw,
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::kNoFlags,
                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
            );
            RawMachineAssembler::Return(raw, RawMachineAssembler::Parameter(raw, which as usize));
            CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(raw))
        };
        {
            // call the select.
            rt::local!(bytes, [i8; kDoubleSize as usize]);
            rt::local!(output, rt::Align8<[i8; 8]>);
            let mut expected_size: i32 = 0;
            rt::local!(csig, CSignatureOf_i32);
            CSignatureOf_i32::ctor(csig);
            let wrapper: DirectHandle<Code>;
            let expected_ret: i32;
            {
                // Wrap the select code with a callable function that passes constants.
                rt::local!(wrap_zone, Zone);
                Zone::ctor(wrap_zone, allocator, c"MixedParamTest".as_ptr());
                let _wrap_zone = rt::guard(wrap_zone);
                rt::local!(graph, TFGraph);
                TFGraph::ctor(graph, wrap_zone);
                let cdesc = Linkage::GetSimplifiedCDescriptor(
                    wrap_zone,
                    &raw const (*csig).base.base,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                );
                rt::local!(raw, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    raw,
                    isolate,
                    graph,
                    cdesc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::kNoFlags,
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let target = RawMachineAssembler::HeapConstant(raw, Handle::<HeapObject>::new_T_172::<Code>(select));
                let inputs = Zone::AllocateArray::<*mut Node>(wrap_zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v_1 = input_count;
                input_count = v_1.wrapping_add(1);
                *inputs.offset(v_1 as isize) = target;
                let mut constant: isize = 0x0102030405060708;
                for i in 0..num_params {
                    let param_type = Signature::<MachineType>::GetParam(sig, i as usize);
                    let mut konst: *mut Node = std::ptr::null_mut::<Node>();
                    if param_type.op_eq(MachineType::Int32()) {
                        let mut value: [i32; 1] = [constant as i32];
                        konst = RawMachineAssembler::Int32Constant(raw, value[0]);
                        if i == which {
                            expected_size = 4;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 4i32 as usize);
                        }
                    }
                    if param_type.op_eq(MachineType::Int64()) {
                        let mut value: [isize; 1] = [constant];
                        konst = RawMachineAssembler::Int64Constant(raw, value[0]);
                        if i == which {
                            expected_size = 8;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 8i32 as usize);
                        }
                    }
                    if param_type.op_eq(MachineType::Float32()) {
                        let mut value: [f32; 1] = [constant as f32];
                        konst = RawMachineAssembler::Float32Constant(raw, value[0]);
                        if i == which {
                            expected_size = 4;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 4i32 as usize);
                        }
                    }
                    if param_type.op_eq(MachineType::Float64()) {
                        let mut value: [f64; 1] = [constant as f64];
                        konst = RawMachineAssembler::Float64Constant(raw, value[0]);
                        if i == which {
                            expected_size = 8;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 8i32 as usize);
                        }
                    }
                    rt::check!(!konst.is_null(), V8_Fatal, c"(konst) != nullptr");
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    *inputs.offset(v_2 as isize) = konst;
                    let kIncrement: isize = 0x1010101010101010;
                    constant = AddWithWraparound_isize(constant, kIncrement);
                }
                let call = RawMachineAssembler::CallN(raw, desc, input_count, inputs);
                RawMachineAssembler::StoreToPointer(
                    raw,
                    &raw mut (*output).0 as *mut rt::c_void,
                    Signature::<MachineType>::GetReturn(sig, 0).representation(),
                    call,
                );
                expected_ret = constant as i32;
                RawMachineAssembler::Return(raw, RawMachineAssembler::Int32Constant(raw, expected_ret));
                wrapper = DirectHandle::<Code>::internal_new_T_674_f08ef(CompileGraph(
                    isolate,
                    c"Select-mixed-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::ExportForTest(raw),
                ));
            }
            rt::local!(runnable, CodeRunner_i32);
            CodeRunner_i32::ctor(runnable, isolate, wrapper, &raw mut (*csig).base.base);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                expected_ret,
                CallHelper::<i32>::compiler_Call_27_e7059(runnable as *mut CallHelper<i32>),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_ret == runnable.Call()");
            for i in 0..expected_size {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    *(bytes as *mut i8).offset(i as isize) as i32,
                    *(&raw mut (*output).0 as *mut i8).offset(i as isize) as i32,
                );
                rt::check!(_cmp, V8_Fatal, c"static_cast<int>(bytes[i]) == static_cast<int>(output[i])");
            }
        }
    }
}

pub static MixedParamTest_types: rt::Global<[MachineType; 19]> = rt::Global::new([
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
]);

pub unsafe fn TestStackSlot_f64(isolate: *mut Isolate, slot_type: MachineType, expected: f64) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()) < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(palloc, Allocator);
    Allocator::ctor(palloc, &raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2);
    let _palloc = rt::guard(palloc);
    rt::local!(ralloc, Allocator);
    Allocator::ctor(ralloc, &raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1);
    let _ralloc = rt::guard(ralloc);
    let mut config = RegisterConfig::new(palloc, ralloc);
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"TestStackSlot".as_ptr());
    let _zone = rt::guard(zone);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 12);
    SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Int32());
    for _ in 0..10i32 {
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Int32());
    }
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, slot_type);
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
    let sig = SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder);
    let desc = RegisterConfig::Create(&raw mut config, zone, sig);
    // Create inner function g. g has lots of parameters so that they are passed
    // over the stack.
    rt::local!(graph, TFGraph);
    TFGraph::ctor(graph, zone);
    rt::local!(g, RawMachineAssembler);
    RawMachineAssembler::ctor(
        g,
        isolate,
        graph,
        desc,
        MachineType::PointerRepresentation(),
        MachineOperatorBuilder::kNoFlags,
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
    );
    RawMachineAssembler::Store(
        g,
        slot_type.representation(),
        RawMachineAssembler::Parameter(g, 11),
        RawMachineAssembler::Parameter(g, 10),
        kNoWriteBarrier,
    );
    RawMachineAssembler::Return(g, RawMachineAssembler::Parameter(g, 9));
    let inner = CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(g));
    // Create function f with a stack slot which calls the inner function g.
    rt::local!(f, BufferedRawMachineAssemblerTester<f64>);
    BufferedRawMachineAssemblerTester::<f64>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_edc2a(
        f, isolate, zone, slot_type,
    );
    let _f = rt::guard(f);
    let target = RawMachineAssembler::HeapConstant(
        &raw mut (*f).base.base_RawMachineAssembler,
        Handle::<HeapObject>::new_T_172::<Code>(inner),
    );
    let stack_slot = RawMachineAssembler::StackSlot_MachineRepresentation(
        &raw mut (*f).base.base_RawMachineAssembler,
        slot_type.representation(),
        0,
    );
    rt::local!(nodes, [*mut Node; 14]);
    let mut input_count: i32 = 0;
    let v_1 = input_count;
    input_count = v_1.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_1 as isize) = target;
    for i in 0..10i32 {
        *(nodes as *mut *mut Node).offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::Int32Constant(&raw mut (*f).base.base_RawMachineAssembler, i);
    }
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_3 as isize) = BufferedRawMachineAssemblerTester::<f64>::Parameter(f, 0);
    let v_4 = input_count;
    input_count = v_4.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_4 as isize) = stack_slot;
    RawMachineAssembler::CallN(
        &raw mut (*f).base.base_RawMachineAssembler,
        desc,
        input_count,
        nodes as *const *mut Node,
    );
    BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
        f,
        RawMachineAssembler::Load_Node_ptr(
            &raw mut (*f).base.base_RawMachineAssembler,
            slot_type,
            stack_slot,
            RawMachineAssembler::IntPtrConstant(&raw mut (*f).base.base_RawMachineAssembler, 0),
        ),
    );
    let _cmp = CmpEQImpl_f64_f64(
        expected,
        BufferedRawMachineAssemblerTester::<f64>::compiler_Call_f64_f64_155_96ce5(f, expected),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == f.Call(expected)");
}

pub unsafe fn TestStackSlot_f32(isolate: *mut Isolate, slot_type: MachineType, expected: f32) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()) < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(palloc, Allocator);
    Allocator::ctor(palloc, &raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2);
    let _palloc = rt::guard(palloc);
    rt::local!(ralloc, Allocator);
    Allocator::ctor(ralloc, &raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1);
    let _ralloc = rt::guard(ralloc);
    let mut config = RegisterConfig::new(palloc, ralloc);
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"TestStackSlot".as_ptr());
    let _zone = rt::guard(zone);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 12);
    SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Int32());
    for _ in 0..10i32 {
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Int32());
    }
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, slot_type);
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
    let sig = SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder);
    let desc = RegisterConfig::Create(&raw mut config, zone, sig);
    // Create inner function g. g has lots of parameters so that they are passed
    // over the stack.
    rt::local!(graph, TFGraph);
    TFGraph::ctor(graph, zone);
    rt::local!(g, RawMachineAssembler);
    RawMachineAssembler::ctor(
        g,
        isolate,
        graph,
        desc,
        MachineType::PointerRepresentation(),
        MachineOperatorBuilder::kNoFlags,
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
    );
    RawMachineAssembler::Store(
        g,
        slot_type.representation(),
        RawMachineAssembler::Parameter(g, 11),
        RawMachineAssembler::Parameter(g, 10),
        kNoWriteBarrier,
    );
    RawMachineAssembler::Return(g, RawMachineAssembler::Parameter(g, 9));
    let inner = CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(g));
    // Create function f with a stack slot which calls the inner function g.
    rt::local!(f, BufferedRawMachineAssemblerTester<f32>);
    BufferedRawMachineAssemblerTester::<f32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_4a6a2(
        f, isolate, zone, slot_type,
    );
    let _f = rt::guard(f);
    let target = RawMachineAssembler::HeapConstant(
        &raw mut (*f).base.base_RawMachineAssembler,
        Handle::<HeapObject>::new_T_172::<Code>(inner),
    );
    let stack_slot = RawMachineAssembler::StackSlot_MachineRepresentation(
        &raw mut (*f).base.base_RawMachineAssembler,
        slot_type.representation(),
        0,
    );
    rt::local!(nodes, [*mut Node; 14]);
    let mut input_count: i32 = 0;
    let v_1 = input_count;
    input_count = v_1.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_1 as isize) = target;
    for i in 0..10i32 {
        *(nodes as *mut *mut Node).offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::Int32Constant(&raw mut (*f).base.base_RawMachineAssembler, i);
    }
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_3 as isize) = BufferedRawMachineAssemblerTester::<f32>::Parameter(f, 0);
    let v_4 = input_count;
    input_count = v_4.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_4 as isize) = stack_slot;
    RawMachineAssembler::CallN(
        &raw mut (*f).base.base_RawMachineAssembler,
        desc,
        input_count,
        nodes as *const *mut Node,
    );
    BufferedRawMachineAssemblerTester::<f32>::compiler_Return_Node_ptr_eca1a(
        f,
        RawMachineAssembler::Load_Node_ptr(
            &raw mut (*f).base.base_RawMachineAssembler,
            slot_type,
            stack_slot,
            RawMachineAssembler::IntPtrConstant(&raw mut (*f).base.base_RawMachineAssembler, 0),
        ),
    );
    let _cmp = CmpEQImpl_f32_f32(
        expected,
        BufferedRawMachineAssemblerTester::<f32>::compiler_Call_f32_f32_155_2647c(f, expected),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == f.Call(expected)");
}

pub unsafe fn TestStackSlot_i32(isolate: *mut Isolate, slot_type: MachineType, expected: i32) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()) < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(palloc, Allocator);
    Allocator::ctor(palloc, &raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2);
    let _palloc = rt::guard(palloc);
    rt::local!(ralloc, Allocator);
    Allocator::ctor(ralloc, &raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1);
    let _ralloc = rt::guard(ralloc);
    let mut config = RegisterConfig::new(palloc, ralloc);
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"TestStackSlot".as_ptr());
    let _zone = rt::guard(zone);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 12);
    SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Int32());
    for _ in 0..10i32 {
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Int32());
    }
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, slot_type);
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
    let sig = SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder);
    let desc = RegisterConfig::Create(&raw mut config, zone, sig);
    // Create inner function g. g has lots of parameters so that they are passed
    // over the stack.
    rt::local!(graph, TFGraph);
    TFGraph::ctor(graph, zone);
    rt::local!(g, RawMachineAssembler);
    RawMachineAssembler::ctor(
        g,
        isolate,
        graph,
        desc,
        MachineType::PointerRepresentation(),
        MachineOperatorBuilder::kNoFlags,
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
    );
    RawMachineAssembler::Store(
        g,
        slot_type.representation(),
        RawMachineAssembler::Parameter(g, 11),
        RawMachineAssembler::Parameter(g, 10),
        kNoWriteBarrier,
    );
    RawMachineAssembler::Return(g, RawMachineAssembler::Parameter(g, 9));
    let inner = CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(g));
    // Create function f with a stack slot which calls the inner function g.
    rt::local!(f, BufferedRawMachineAssemblerTester<i32>);
    BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_8f6c9(
        f, isolate, zone, slot_type,
    );
    let _f = rt::guard(f);
    let target = RawMachineAssembler::HeapConstant(
        &raw mut (*f).base.base_RawMachineAssembler,
        Handle::<HeapObject>::new_T_172::<Code>(inner),
    );
    let stack_slot = RawMachineAssembler::StackSlot_MachineRepresentation(
        &raw mut (*f).base.base_RawMachineAssembler,
        slot_type.representation(),
        0,
    );
    rt::local!(nodes, [*mut Node; 14]);
    let mut input_count: i32 = 0;
    let v_1 = input_count;
    input_count = v_1.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_1 as isize) = target;
    for i in 0..10i32 {
        *(nodes as *mut *mut Node).offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::Int32Constant(&raw mut (*f).base.base_RawMachineAssembler, i);
    }
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_3 as isize) = BufferedRawMachineAssemblerTester::<i32>::Parameter(f, 0);
    let v_4 = input_count;
    input_count = v_4.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_4 as isize) = stack_slot;
    RawMachineAssembler::CallN(
        &raw mut (*f).base.base_RawMachineAssembler,
        desc,
        input_count,
        nodes as *const *mut Node,
    );
    BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
        f,
        RawMachineAssembler::Load_Node_ptr(
            &raw mut (*f).base.base_RawMachineAssembler,
            slot_type,
            stack_slot,
            RawMachineAssembler::IntPtrConstant(&raw mut (*f).base.base_RawMachineAssembler, 0),
        ),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        expected,
        BufferedRawMachineAssemblerTester::<i32>::compiler_Call_i32_i32_155_bf5a2(f, expected),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == f.Call(expected)");
}

pub unsafe fn TestStackSlot_isize(isolate: *mut Isolate, slot_type: MachineType, expected: isize) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()) < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0),
        RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
    rt::local!(palloc, Allocator);
    Allocator::ctor(palloc, &raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2);
    let _palloc = rt::guard(palloc);
    rt::local!(ralloc, Allocator);
    Allocator::ctor(ralloc, &raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1);
    let _ralloc = rt::guard(ralloc);
    let mut config = RegisterConfig::new(palloc, ralloc);
    rt::local!(zone, Zone);
    Zone::ctor(zone, Isolate::allocator(isolate), c"TestStackSlot".as_ptr());
    let _zone = rt::guard(zone);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 12);
    SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Int32());
    for _ in 0..10i32 {
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Int32());
    }
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, slot_type);
    SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
    let sig = SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder);
    let desc = RegisterConfig::Create(&raw mut config, zone, sig);
    // Create inner function g. g has lots of parameters so that they are passed
    // over the stack.
    rt::local!(graph, TFGraph);
    TFGraph::ctor(graph, zone);
    rt::local!(g, RawMachineAssembler);
    RawMachineAssembler::ctor(
        g,
        isolate,
        graph,
        desc,
        MachineType::PointerRepresentation(),
        MachineOperatorBuilder::kNoFlags,
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
    );
    RawMachineAssembler::Store(
        g,
        slot_type.representation(),
        RawMachineAssembler::Parameter(g, 11),
        RawMachineAssembler::Parameter(g, 10),
        kNoWriteBarrier,
    );
    RawMachineAssembler::Return(g, RawMachineAssembler::Parameter(g, 9));
    let inner = CompileGraph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::ExportForTest(g));
    // Create function f with a stack slot which calls the inner function g.
    rt::local!(f, BufferedRawMachineAssemblerTester<isize>);
    BufferedRawMachineAssemblerTester::<isize>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_2fd95(
        f, isolate, zone, slot_type,
    );
    let _f = rt::guard(f);
    let target = RawMachineAssembler::HeapConstant(
        &raw mut (*f).base.base_RawMachineAssembler,
        Handle::<HeapObject>::new_T_172::<Code>(inner),
    );
    let stack_slot = RawMachineAssembler::StackSlot_MachineRepresentation(
        &raw mut (*f).base.base_RawMachineAssembler,
        slot_type.representation(),
        0,
    );
    rt::local!(nodes, [*mut Node; 14]);
    let mut input_count: i32 = 0;
    let v_1 = input_count;
    input_count = v_1.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_1 as isize) = target;
    for i in 0..10i32 {
        *(nodes as *mut *mut Node).offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::Int32Constant(&raw mut (*f).base.base_RawMachineAssembler, i);
    }
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_3 as isize) = BufferedRawMachineAssemblerTester::<isize>::Parameter(f, 0);
    let v_4 = input_count;
    input_count = v_4.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_4 as isize) = stack_slot;
    RawMachineAssembler::CallN(
        &raw mut (*f).base.base_RawMachineAssembler,
        desc,
        input_count,
        nodes as *const *mut Node,
    );
    BufferedRawMachineAssemblerTester::<isize>::compiler_Return_Node_ptr_c3d1a(
        f,
        RawMachineAssembler::Load_Node_ptr(
            &raw mut (*f).base.base_RawMachineAssembler,
            slot_type,
            stack_slot,
            RawMachineAssembler::IntPtrConstant(&raw mut (*f).base.base_RawMachineAssembler, 0),
        ),
    );
    let _cmp = CmpEQImpl_isize_isize(
        expected,
        BufferedRawMachineAssemblerTester::<isize>::compiler_Call_isize_isize_155_2c1b3(f, expected),
    );
    rt::check!(_cmp, V8_Fatal, c"expected == f.Call(expected)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 0 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 0) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                0,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_52ae);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                955,
            ),
            unique_ptr_52ae::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test,
                >::internal_new_9bcda());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 1 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 1) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                1,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a35d_2a35d);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    956,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                956,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                956,
            ),
            __Cr_unique_ptr_a35d_2a35d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test,
                >::internal_new_f4b0a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 2 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 2) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                2,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b88e);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    957,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                957,
            ),
            unique_ptr_b88e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test,
                >::internal_new_64403());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 3 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 3) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                3,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a121);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    958,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                958,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                958,
            ),
            unique_ptr_a121::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test,
                >::internal_new_aec5d32d4a81cd58());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 4 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 4) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                4,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df9a);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    959,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                959,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                959,
            ),
            unique_ptr_df9a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test,
                >::internal_new_b29f2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 5 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 5) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                5,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0af7);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    960,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                960,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                960,
            ),
            unique_ptr_0af7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test,
                >::internal_new_d2460());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 6 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 6) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                6,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0033);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    961,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                961,
            ),
            unique_ptr_0033::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test,
                >::internal_new_8dcf0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 7 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 7) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                7,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89af);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    962,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                962,
            ),
            unique_ptr_89af::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test,
                >::internal_new_4916a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 8 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 8) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                8,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2218);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    963,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                963,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                963,
            ),
            unique_ptr_2218::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test,
                >::internal_new_10edd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 9 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 9) {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                9,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d18);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    964,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                964,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                964,
            ),
            unique_ptr_6d18::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test,
                >::internal_new_b45a9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 10 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 10)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                10,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06fe);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    965,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                965,
            ),
            unique_ptr_06fe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test,
                >::internal_new_643da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_10_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 11 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 11)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                11,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c23a);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    966,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                966,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                966,
            ),
            unique_ptr_c23a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test,
                >::internal_new_4ea2f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_11_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 12 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 12)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                12,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_37b4);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_12".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    967,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                967,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                967,
            ),
            unique_ptr_37b4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test,
                >::internal_new_497eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_12_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 13 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 13)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                13,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f82a);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    968,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                968,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                968,
            ),
            unique_ptr_f82a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test,
                >::internal_new_b7359());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_13_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 14 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 14)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                14,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0557);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_14".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    969,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                969,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                969,
            ),
            unique_ptr_0557::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test,
                >::internal_new_4a9c7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_14_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 15 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 15)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                15,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c49);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    970,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                970,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                970,
            ),
            unique_ptr_4c49::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test,
                >::internal_new_93d91());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_15_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 16 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 16)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                16,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c87e_5c87e);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    971,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                971,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                971,
            ),
            __Cr_unique_ptr_c87e_5c87e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test,
                >::internal_new_2b8fb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 17 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 17)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                17,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_13d3);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_17".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    972,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                972,
            ),
            unique_ptr_13d3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test,
                >::internal_new_a5b86());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_17_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 18 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 18)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                18,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6cfe);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_18".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    973,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                973,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                973,
            ),
            unique_ptr_6cfe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test,
                >::internal_new_0c749());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_18_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if 19 < kNumRegisters && RegisterConfiguration::IsAllocatableGeneralCode(RegisterConfiguration::Default_(), 19)
        {
            Test_RunInt32SubWithRet(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                19,
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a898);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_pairs_19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    974,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                974,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                974,
            ),
            unique_ptr_a898::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test,
                >::internal_new_ef79d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_pairs_19_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sig = Int32Signature::new(2);
        let mut pairs = RegisterPairs::new();
        while Pairs::More(&raw mut pairs.base) {
            rt::local!(allocator, AccountingAllocator);
            AccountingAllocator::ctor(allocator);
            let _allocator = rt::guard(allocator);
            rt::local!(zone, Zone);
            Zone::ctor(zone, allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(zone);
            let mut parray = rt::room!([i32; 1]);
            let mut rarray = rt::room!([i32; 1]);
            Pairs::Next(&raw mut pairs.base, &raw mut rarray[0], &raw mut parray[0], true);
            rt::local!(params, Allocator);
            Allocator::ctor(params, &raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
            let _params = rt::guard(params);
            rt::local!(rets, Allocator);
            Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
            let _rets = rt::guard(rets);
            let mut config = RegisterConfig::new(params, rets);
            TestInt32Sub(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>),
            );
        }
    }
}

pub static RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2b99);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32Sub_all_allocatable_single".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    976,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                976,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                976,
            ),
            unique_ptr_2b99::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test,
                >::internal_new_5f24f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32Sub_all_allocatable_single_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_vtable {
        destroy: RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sig = Int32Signature::new(20);
        let mut pairs = RegisterPairs::new();
        while Pairs::More(&raw mut pairs.base) {
            rt::local!(allocator, AccountingAllocator);
            AccountingAllocator::ctor(allocator);
            let _allocator = rt::guard(allocator);
            rt::local!(zone, Zone);
            Zone::ctor(zone, allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(zone);
            let mut parray = rt::room!([i32; 2]);
            let mut rarray: [i32; 1] =
                [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
            Pairs::Next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::local!(params, Allocator);
            Allocator::ctor(params, &raw mut parray as *mut i32, 2, std::ptr::null_mut::<i32>(), 0);
            let _params = rt::guard(params);
            rt::local!(rets, Allocator);
            Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
            let _rets = rt::guard(rets);
            let mut config = RegisterConfig::new(params, rets);
            CopyTwentyInt32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>),
            );
        }
    }
}

pub static RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_test_info_() {
    *RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_df33_fdf33);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_CopyTwentyInt32_all_allocatable_pairs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    992,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                992,
            ),
            __Cr_unique_ptr_df33_fdf33::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test,
                >::internal_new_f746d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_CopyTwentyInt32_all_allocatable_pairs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_1_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_1_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_1_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_1_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_1_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_1_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_1_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            1,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f40);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1015,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1015,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1015,
            ),
            unique_ptr_2f40::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_1_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_1_Test>::internal_new_b4a99(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_2_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_2_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_2_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_2_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_2_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_2_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            2,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd02);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1016,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1016,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1016,
            ),
            unique_ptr_dd02::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_2_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_2_Test>::internal_new_e26d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_3_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_3_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_3_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_3_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_3_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_3_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_3_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            3,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e94);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1017,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1017,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1017,
            ),
            unique_ptr_4e94::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_3_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_3_Test>::internal_new_be217(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_4_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_4_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_4_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_4_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_4_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_4_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_4_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            4,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_4_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d14d);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1018,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1018,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1018,
            ),
            unique_ptr_d14d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_4_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_4_Test>::internal_new_d4968(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_5_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_5_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_5_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_5_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_5_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_5_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_5_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            5,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_5_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f518);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1019,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1019,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1019,
            ),
            unique_ptr_f518::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_5_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_5_Test>::internal_new_fe759c163d44fc59(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_7_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_7_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_7_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_7_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_7_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_7_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_7_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            7,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_7_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59ab);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1020,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1020,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1020,
            ),
            unique_ptr_59ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_7_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_7_Test>::internal_new_d92a1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_9_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_9_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_9_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_9_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_9_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_9_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_9_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_9_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            9,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1082_b1082);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1021,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1021,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1021,
            ),
            __Cr_unique_ptr_1082_b1082::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_9_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_9_Test>::internal_new_0ea64(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_11_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_11_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_11_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_11_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_11_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_11_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_11_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_11_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_11_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_11_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_11_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            11,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_11_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_04fe);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1022,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1022,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1022,
            ),
            unique_ptr_04fe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_11_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_11_Test>::internal_new_4de52(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_11_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_17_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_17_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_17_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_17_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_17_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_17_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_17_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_17_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_17_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_17_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_17_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            17,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_17_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b19e);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_17".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1023,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1023,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1023,
            ),
            unique_ptr_b19e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_17_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_17_Test>::internal_new_8fe1a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_17_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_19_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_19_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_19_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_19_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_19_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_19_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Run_Int32_WeightedSum_19_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_WeightedSum_19_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_WeightedSum_19_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_WeightedSum_19_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_WeightedSum_19_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_WeightedSum_of_size(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            19,
        );
    }
}

pub static RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_WeightedSum_19_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dc35_0dc35);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_WeightedSum_19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1024,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1024,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1024,
            ),
            __Cr_unique_ptr_dc35_0dc35::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_WeightedSum_19_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_WeightedSum_19_Test>::internal_new_0ab81(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_WeightedSum_19_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_0_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_0_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_0_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_0_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_0_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_0_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_0_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_0_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_0(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_0_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_362c);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1032,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1032,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1032,
            ),
            unique_ptr_362c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_0_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_0_Test>::internal_new_4f110(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_1_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_1_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_1_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_1_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_1_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_1_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_1_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_1_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_1(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_1_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c833_ac833);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1033,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1033,
            ),
            __Cr_unique_ptr_c833_ac833::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_1_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_1_Test>::internal_new_49778(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_2_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_2_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_2_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_2_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_2_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_2_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_2_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_2(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_2_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3d7);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1034,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1034,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1034,
            ),
            unique_ptr_e3d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_2_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_2_Test>::internal_new_5e0e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_3_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_3_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_3_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_3_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_3_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_3_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_3_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_3_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_3(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_3_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7243);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1035,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1035,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1035,
            ),
            unique_ptr_7243::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_3_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_3_Test>::internal_new_2fbec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_4_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_4_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_4_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_4_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_4_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_4_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_4_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_4_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_4_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_4_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_4(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_4_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_4_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac2a);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1036,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1036,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1036,
            ),
            unique_ptr_ac2a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_4_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_4_Test>::internal_new_b8fdb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_5_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_5_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_5_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_5_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_5_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_5_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_5_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_5_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_5_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_5_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_5(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_5_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_5_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9188);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1037,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1037,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1037,
            ),
            unique_ptr_9188::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_5_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_5_Test>::internal_new_2e23b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_6_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_6_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_6_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_6_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_6_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_6_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_6_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_6_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_6_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_6_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_6(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_6_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff21);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1038,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1038,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1038,
            ),
            unique_ptr_ff21::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_6_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_6_Test>::internal_new_98ad9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_11_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_11_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_11_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_11_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_11_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_11_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_11_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_11_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_11_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_11_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_11_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_11_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_11_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_11_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_11_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_11_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_11(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_11_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_11_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_11_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_696f);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1039,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1039,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1039,
            ),
            unique_ptr_696f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_11_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_11_Test>::internal_new_e9858(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_11_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_15_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_15_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_15_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_15_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_15_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_15_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_15_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_15_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_15_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_15_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_15_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_15_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_15_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_15_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_15_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_15_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_15(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_15_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_15_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_15_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff11_eff11);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1040,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1040,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1040,
            ),
            __Cr_unique_ptr_ff11_eff11::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_15_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_15_Test>::internal_new_e3bef(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_15_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_19_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_19_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_19_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_19_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_19_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_19_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_19_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_19_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_19_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_19_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_19_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_19_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_19_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_19_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_19_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_19_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_19(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_19_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_19_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_19_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e590);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1041,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1041,
            ),
            unique_ptr_e590::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_19_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_19_Test>::internal_new_87b0c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_19_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_45_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_45_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_45_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_45_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_45_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_45_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_45_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_45_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_45_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_45_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_45_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_45_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_45_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_45_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_45_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_45_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_45(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_45_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_45_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_45_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25c7);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_45".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1042,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1042,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1042,
            ),
            unique_ptr_25c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_45_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_45_Test>::internal_new_0c59d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_45_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_62_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_62_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_62_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_62_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_62_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_62_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_62_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_62_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_62_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_62_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_62_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_62_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_62_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_62_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_62_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_62_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_62(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_62_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_62_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_62_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e56);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_62".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1043,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1043,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1043,
            ),
            unique_ptr_5e56::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_62_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_62_Test>::internal_new_9cd09(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_62_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_63_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Run_Int32_Select_63_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_63_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_63_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_63_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_63_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_63_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Run_Int32_Select_63_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Run_Int32_Select_63_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Run_Int32_Select_63_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Run_Int32_Select_63_Test_vtable {
        destroy: RunNativeCallsTest_Run_Int32_Select_63_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Run_Int32_Select_63_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Run_Int32_Select_63_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Run_Int32_Select_63_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Run_Int32_Select_63_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Test_Int32_Select_63(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
    }
}

pub static RunNativeCallsTest_Run_Int32_Select_63_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Run_Int32_Select_63_Test_test_info_() {
    *RunNativeCallsTest_Run_Int32_Select_63_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_feb5);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_Int32_Select_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1044,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1044,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1044,
            ),
            unique_ptr_feb5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Run_Int32_Select_63_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Run_Int32_Select_63_Test>::internal_new_f7c80(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Run_Int32_Select_63_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Int64Select_registers_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Int64Select_registers_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Int64Select_registers_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Int64Select_registers_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Int64Select_registers_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Int64Select_registers_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Int64Select_registers_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_Int64Select_registers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Int64Select_registers_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Int64Select_registers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Int64Select_registers_Test_vtable {
        destroy: RunNativeCallsTest_Int64Select_registers_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Int64Select_registers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Int64Select_registers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Int64Select_registers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Int64Select_registers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if RegisterConfiguration::num_allocatable_general_registers(RegisterConfiguration::Default_()) < 2 {
            return;
        }
        // TODO(titzer): int64 on 32-bit platforms
        if kSystemPointerSize < 8 {
            return;
        }
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::GetAllocatableGeneralCode(RegisterConfiguration::Default_(), 0)];
        let mut sig = ArgsBuffer_Sig::<isize>::local_new_i32_73d71(2);
        let mut pairs = RegisterPairs::new();
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        while Pairs::More(&raw mut pairs.base) {
            let mut parray = rt::room!([i32; 2]);
            Pairs::Next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::local!(params, Allocator);
            Allocator::ctor(params, &raw mut parray as *mut i32, 2, std::ptr::null_mut::<i32>(), 0);
            let _params = rt::guard(params);
            rt::local!(rets, Allocator);
            Allocator::ctor(rets, &raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0);
            let _rets = rt::guard(rets);
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            RunSelect_isize_0(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_isize_1(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
        }
    }
}

pub static RunNativeCallsTest_Int64Select_registers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Int64Select_registers_Test_test_info_() {
    *RunNativeCallsTest_Int64Select_registers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c163);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int64Select_registers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1046,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1046,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1046,
            ),
            unique_ptr_c163::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Int64Select_registers_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Int64Select_registers_Test>::internal_new_b31d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Int64Select_registers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float32Select_registers_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float32Select_registers_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Float32Select_registers_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Float32Select_registers_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Float32Select_registers_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Float32Select_registers_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Float32Select_registers_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Float32Select_registers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Float32Select_registers_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Float32Select_registers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Float32Select_registers_Test_vtable {
        destroy: RunNativeCallsTest_Float32Select_registers_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Float32Select_registers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Float32Select_registers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Float32Select_registers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Float32Select_registers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()) < 2 {
            return;
        }
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::GetAllocatableFloatCode(RegisterConfiguration::Default_(), 0)];
        let mut sig = ArgsBuffer_Sig::<f32>::local_new_i32_ee1fe(2);
        // Although we want to create 32-bit float register parameters for this test,
        // wasm::LinkageAllocator (used by RegisterConfig below) expects an array of
        // double registers. On arm, it uses this array to allocate a D register
        // first, and remaps it to an (even-numbered) S register if a Float32 was
        // requested (see wasm::LinkageAllocator::NextFpReg).
        let mut pairs = Float64RegisterPairs::new();
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        while Pairs::More(&raw mut pairs.base) {
            let mut parray = rt::room!([i32; 2]);
            Pairs::Next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::local!(params, Allocator);
            Allocator::ctor(params, std::ptr::null_mut::<i32>(), 0, &raw mut parray as *mut i32, 2);
            let _params = rt::guard(params);
            rt::local!(rets, Allocator);
            Allocator::ctor(rets, std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1);
            let _rets = rt::guard(rets);
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            RunSelect_f32_0(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f32_1(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
        }
    }
}

pub static RunNativeCallsTest_Float32Select_registers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Float32Select_registers_Test_test_info_() {
    *RunNativeCallsTest_Float32Select_registers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b647);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32Select_registers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1072,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1072,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1072,
            ),
            unique_ptr_b647::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Float32Select_registers_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Float32Select_registers_Test>::internal_new_5f5b7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Float32Select_registers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float64Select_registers_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float64Select_registers_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Float64Select_registers_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Float64Select_registers_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Float64Select_registers_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Float64Select_registers_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Float64Select_registers_Test),
    pub Setup:
        unsafe fn(*mut RunNativeCallsTest_Float64Select_registers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Float64Select_registers_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Float64Select_registers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Float64Select_registers_Test_vtable {
        destroy: RunNativeCallsTest_Float64Select_registers_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Float64Select_registers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Float64Select_registers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Float64Select_registers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Float64Select_registers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::Default_()) < 2 {
            return;
        }
        if RegisterConfiguration::num_allocatable_general_registers(RegisterConfiguration::Default_()) < 2 {
            return;
        }
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
        let mut sig = ArgsBuffer_Sig::<f64>::local_new_i32_46343(2);
        let mut pairs = Float64RegisterPairs::new();
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        while Pairs::More(&raw mut pairs.base) {
            let mut parray = rt::room!([i32; 2]);
            Pairs::Next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::local!(params, Allocator);
            Allocator::ctor(params, std::ptr::null_mut::<i32>(), 0, &raw mut parray as *mut i32, 2);
            let _params = rt::guard(params);
            rt::local!(rets, Allocator);
            Allocator::ctor(rets, std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1);
            let _rets = rt::guard(rets);
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            RunSelect_f64_0(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f64_1(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
        }
    }
}

pub static RunNativeCallsTest_Float64Select_registers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Float64Select_registers_Test_test_info_() {
    *RunNativeCallsTest_Float64Select_registers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_927c);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64Select_registers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1102,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1102,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1102,
            ),
            unique_ptr_927c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Float64Select_registers_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Float64Select_registers_Test>::internal_new_1b0f4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Float64Select_registers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float32Select_stack_params_return_reg_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Float32Select_stack_params_return_reg_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Float32Select_stack_params_return_reg_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Float32Select_stack_params_return_reg_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Float32Select_stack_params_return_reg_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Float32Select_stack_params_return_reg_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Float32Select_stack_params_return_reg_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_vtable {
        destroy: RunNativeCallsTest_Float32Select_stack_params_return_reg_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Float32Select_stack_params_return_reg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Float32Select_stack_params_return_reg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Float32Select_stack_params_return_reg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::GetAllocatableFloatCode(RegisterConfiguration::Default_(), 0)];
        rt::local!(params, Allocator);
        Allocator::ctor(params, std::ptr::null_mut::<i32>(), 0, std::ptr::null_mut::<i32>(), 0);
        let _params = rt::guard(params);
        rt::local!(rets, Allocator);
        Allocator::ctor(rets, std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1);
        let _rets = rt::guard(rets);
        let mut config = RegisterConfig::new(params, rets);
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        for count in 1..6i32 {
            let mut sig = ArgsBuffer_Sig::<f32>::local_new_i32_ee1fe(count);
            let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            RunSelect_f32_0(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f32_1(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f32_2(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f32_3(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f32_4(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f32_5(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
        }
    }
}

pub static RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_test_info_() {
    *RunNativeCallsTest_Float32Select_stack_params_return_reg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ef2);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32Select_stack_params_return_reg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1127,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1127,
            ),
            unique_ptr_9ef2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Float32Select_stack_params_return_reg_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Float32Select_stack_params_return_reg_Test,
                >::internal_new_d4b6b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Float32Select_stack_params_return_reg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float64Select_stack_params_return_reg_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Float64Select_stack_params_return_reg_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Float64Select_stack_params_return_reg_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Float64Select_stack_params_return_reg_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Float64Select_stack_params_return_reg_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Float64Select_stack_params_return_reg_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Float64Select_stack_params_return_reg_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_vtable {
        destroy: RunNativeCallsTest_Float64Select_stack_params_return_reg_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Float64Select_stack_params_return_reg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Float64Select_stack_params_return_reg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Float64Select_stack_params_return_reg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
        rt::local!(params, Allocator);
        Allocator::ctor(params, std::ptr::null_mut::<i32>(), 0, std::ptr::null_mut::<i32>(), 0);
        let _params = rt::guard(params);
        rt::local!(rets, Allocator);
        Allocator::ctor(rets, std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1);
        let _rets = rt::guard(rets);
        let mut config = RegisterConfig::new(params, rets);
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        for count in 1..6i32 {
            let mut sig = ArgsBuffer_Sig::<f64>::local_new_i32_46343(count);
            let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            RunSelect_f64_0(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f64_1(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f64_2(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f64_3(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f64_4(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
            RunSelect_f64_5(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                desc,
            );
        }
    }
}

pub static RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_test_info_() {
    *RunNativeCallsTest_Float64Select_stack_params_return_reg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8823);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64Select_stack_params_return_reg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1147,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1147,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1147,
            ),
            unique_ptr_8823::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunNativeCallsTest_Float64Select_stack_params_return_reg_Test>,
                >(TestFactoryImpl::<
                    RunNativeCallsTest_Float64Select_stack_params_return_reg_Test,
                >::internal_new_ec560());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Float64Select_stack_params_return_reg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float64StackParamsToStackParams_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_Float64StackParamsToStackParams_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_Float64StackParamsToStackParams_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_Float64StackParamsToStackParams_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_Float64StackParamsToStackParams_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_Float64StackParamsToStackParams_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_Float64StackParamsToStackParams_Test),
    pub Setup: unsafe fn(
        *mut RunNativeCallsTest_Float64StackParamsToStackParams_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_Float64StackParamsToStackParams_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_Float64StackParamsToStackParams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_Float64StackParamsToStackParams_Test_vtable {
        destroy: RunNativeCallsTest_Float64StackParamsToStackParams_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_Float64StackParamsToStackParams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_Float64StackParamsToStackParams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_Float64StackParamsToStackParams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_Float64StackParamsToStackParams_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::GetAllocatableDoubleCode(RegisterConfiguration::Default_(), 0)];
        rt::local!(params, Allocator);
        Allocator::ctor(params, std::ptr::null_mut::<i32>(), 0, std::ptr::null_mut::<i32>(), 0);
        let _params = rt::guard(params);
        rt::local!(rets, Allocator);
        Allocator::ctor(rets, std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1);
        let _rets = rt::guard(rets);
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut sig = ArgsBuffer_Sig::<f64>::local_new_i32_46343(2);
        let mut config = RegisterConfig::new(params, rets);
        let desc = RegisterConfig::Create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        Run_Computation_f64(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            desc,
            Some(Build_Select_With_Call_f64_0),
            Some(Compute_Select_f64_0),
            1098,
        );
        Run_Computation_f64(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            desc,
            Some(Build_Select_With_Call_f64_1),
            Some(Compute_Select_f64_1),
            1099,
        );
    }
}

pub static RunNativeCallsTest_Float64StackParamsToStackParams_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_Float64StackParamsToStackParams_Test_test_info_() {
    *RunNativeCallsTest_Float64StackParamsToStackParams_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc23);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64StackParamsToStackParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1168,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1168,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1168,
            ),
            unique_ptr_bc23::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_Float64StackParamsToStackParams_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_Float64StackParamsToStackParams_Test>::internal_new_3db30(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_Float64StackParamsToStackParams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_0_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_MixedParams_0_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_MixedParams_0_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_MixedParams_0_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_MixedParams_0_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_MixedParams_0_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_MixedParams_0_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_MixedParams_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_MixedParams_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_MixedParams_0_Test_vtable {
        destroy: RunNativeCallsTest_MixedParams_0_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_MixedParams_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_MixedParams_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_MixedParams_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_MixedParams_0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MixedParamTest(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
    }
}

pub static RunNativeCallsTest_MixedParams_0_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_MixedParams_0_Test_test_info_() {
    *RunNativeCallsTest_MixedParams_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6d8);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MixedParams_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1189,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1189,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1189,
            ),
            unique_ptr_c6d8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_MixedParams_0_Test>>(TestFactoryImpl::<
                        RunNativeCallsTest_MixedParams_0_Test,
                    >::internal_new_351b4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_MixedParams_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_1_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_MixedParams_1_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_MixedParams_1_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_MixedParams_1_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_MixedParams_1_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_MixedParams_1_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_MixedParams_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_MixedParams_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_MixedParams_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_MixedParams_1_Test_vtable {
        destroy: RunNativeCallsTest_MixedParams_1_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_MixedParams_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_MixedParams_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_MixedParams_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_MixedParams_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MixedParamTest(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            1,
        );
    }
}

pub static RunNativeCallsTest_MixedParams_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_MixedParams_1_Test_test_info_() {
    *RunNativeCallsTest_MixedParams_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f73);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MixedParams_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1190,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1190,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1190,
            ),
            unique_ptr_2f73::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_MixedParams_1_Test>>(TestFactoryImpl::<
                        RunNativeCallsTest_MixedParams_1_Test,
                    >::internal_new_9cc98(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_MixedParams_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_MixedParams_2_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_MixedParams_2_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_MixedParams_2_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_MixedParams_2_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_MixedParams_2_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_MixedParams_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_MixedParams_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_MixedParams_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_MixedParams_2_Test_vtable {
        destroy: RunNativeCallsTest_MixedParams_2_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_MixedParams_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_MixedParams_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_MixedParams_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_MixedParams_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MixedParamTest(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            2,
        );
    }
}

pub static RunNativeCallsTest_MixedParams_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_MixedParams_2_Test_test_info_() {
    *RunNativeCallsTest_MixedParams_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e2f);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MixedParams_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1191,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1191,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1191,
            ),
            unique_ptr_3e2f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_MixedParams_2_Test>>(TestFactoryImpl::<
                        RunNativeCallsTest_MixedParams_2_Test,
                    >::internal_new_2ee0a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_MixedParams_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_3_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_MixedParams_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_MixedParams_3_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_MixedParams_3_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_MixedParams_3_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_MixedParams_3_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_MixedParams_3_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_MixedParams_3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_MixedParams_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_MixedParams_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_MixedParams_3_Test_vtable {
        destroy: RunNativeCallsTest_MixedParams_3_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_MixedParams_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_MixedParams_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_MixedParams_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_MixedParams_3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MixedParamTest(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            3,
        );
    }
}

pub static RunNativeCallsTest_MixedParams_3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_MixedParams_3_Test_test_info_() {
    *RunNativeCallsTest_MixedParams_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c4a);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MixedParams_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1192,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1192,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1192,
            ),
            unique_ptr_8c4a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_MixedParams_3_Test>>(TestFactoryImpl::<
                        RunNativeCallsTest_MixedParams_3_Test,
                    >::internal_new_4513c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_MixedParams_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotInt32_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotInt32_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt32_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt32_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt32_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt32_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt32_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_RunStackSlotInt32_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_RunStackSlotInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_RunStackSlotInt32_Test_vtable {
        destroy: RunNativeCallsTest_RunStackSlotInt32_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_RunStackSlotInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_RunStackSlotInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_RunStackSlotInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_RunStackSlotInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let magic: i32 = 0x12345678;
        TestStackSlot_i32(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            MachineType::Int32(),
            magic,
        );
    }
}

pub static RunNativeCallsTest_RunStackSlotInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_RunStackSlotInt32_Test_test_info_() {
    *RunNativeCallsTest_RunStackSlotInt32_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1cf5);
            string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunStackSlotInt32".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1194,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                    1194,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                    1194,
                ),
                unique_ptr_1cf5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_RunStackSlotInt32_Test>>(
                        TestFactoryImpl::<RunNativeCallsTest_RunStackSlotInt32_Test>::internal_new_c05a1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunNativeCallsTest_RunStackSlotInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotInt64_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotInt64_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt64_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt64_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt64_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt64_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt64_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_RunStackSlotInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_RunStackSlotInt64_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_RunStackSlotInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_RunStackSlotInt64_Test_vtable {
        destroy: RunNativeCallsTest_RunStackSlotInt64_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_RunStackSlotInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_RunStackSlotInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_RunStackSlotInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_RunStackSlotInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let magic: isize = 0x123456789ABCDEF0;
        TestStackSlot_isize(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            MachineType::Int64(),
            magic,
        );
    }
}

pub static RunNativeCallsTest_RunStackSlotInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_RunStackSlotInt64_Test_test_info_() {
    *RunNativeCallsTest_RunStackSlotInt64_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_cf40);
            string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunStackSlotInt64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1200,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                    1200,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                    1200,
                ),
                unique_ptr_cf40::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_RunStackSlotInt64_Test>>(
                        TestFactoryImpl::<RunNativeCallsTest_RunStackSlotInt64_Test>::internal_new_aab56(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunNativeCallsTest_RunStackSlotInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotFloat32_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotFloat32_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat32_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat32_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat32_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat32_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat32_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_RunStackSlotFloat32_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_RunStackSlotFloat32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_RunStackSlotFloat32_Test_vtable {
        destroy: RunNativeCallsTest_RunStackSlotFloat32_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_RunStackSlotFloat32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_RunStackSlotFloat32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_RunStackSlotFloat32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_RunStackSlotFloat32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let magic: f32 = 1234.125;
        TestStackSlot_f32(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            MachineType::Float32(),
            magic,
        );
    }
}

pub static RunNativeCallsTest_RunStackSlotFloat32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_RunStackSlotFloat32_Test_test_info_() {
    *RunNativeCallsTest_RunStackSlotFloat32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d11c);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunStackSlotFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1206,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1206,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1206,
            ),
            unique_ptr_d11c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_RunStackSlotFloat32_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_RunStackSlotFloat32_Test>::internal_new_35ef8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_RunStackSlotFloat32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotFloat64_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTest_RunStackSlotFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat64_Test),
    pub delete: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat64_Test),
    pub SetUp: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat64_Test),
    pub TearDown: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat64_Test),
    pub TestBody: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat64_Test),
    pub Setup: unsafe fn(*mut RunNativeCallsTest_RunStackSlotFloat64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunNativeCallsTest_RunStackSlotFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTest_RunStackSlotFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTest_RunStackSlotFloat64_Test_vtable {
        destroy: RunNativeCallsTest_RunStackSlotFloat64_Test::dtor,
        delete: |p0| unsafe {
            RunNativeCallsTest_RunStackSlotFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunNativeCallsTest_RunStackSlotFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunNativeCallsTest_RunStackSlotFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunNativeCallsTest_RunStackSlotFloat64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let magic: f64 = 3456.375;
        TestStackSlot_f64(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            MachineType::Float64(),
            magic,
        );
    }
}

pub static RunNativeCallsTest_RunStackSlotFloat64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunNativeCallsTest_RunStackSlotFloat64_Test_test_info_() {
    *RunNativeCallsTest_RunStackSlotFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_277f);
        string::ctor_0(t_1.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunStackSlotFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1211,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1211,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1211,
            ),
            unique_ptr_277f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunNativeCallsTest_RunStackSlotFloat64_Test>>(
                    TestFactoryImpl::<RunNativeCallsTest_RunStackSlotFloat64_Test>::internal_new_fd42e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTest_RunStackSlotFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
