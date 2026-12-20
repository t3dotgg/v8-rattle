// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-native-calls-unittest.cc

use crate::builtin_definitions::builtin;
use crate::lib::memory::{
    UniquePtrLinkageAllocator, UniquePtrRunNativeCallsTestFloat32SelectRegistersTest,
    UniquePtrRunNativeCallsTestFloat32SelectStackParamsReturnRegTest,
    UniquePtrRunNativeCallsTestFloat64SelectRegistersTest,
    UniquePtrRunNativeCallsTestFloat64SelectStackParamsReturnRegTest,
    UniquePtrRunNativeCallsTestFloat64StackParamsToStackParamsTest,
    UniquePtrRunNativeCallsTestInt64SelectRegistersTest, UniquePtrRunNativeCallsTestMixedParams0Test,
    UniquePtrRunNativeCallsTestMixedParams1Test, UniquePtrRunNativeCallsTestMixedParams2Test,
    UniquePtrRunNativeCallsTestMixedParams3Test, UniquePtrRunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest,
    UniquePtrRunNativeCallsTestRunInt32Select0Test, UniquePtrRunNativeCallsTestRunInt32Select11Test,
    UniquePtrRunNativeCallsTestRunInt32Select15Test, UniquePtrRunNativeCallsTestRunInt32Select19Test,
    UniquePtrRunNativeCallsTestRunInt32Select1Test, UniquePtrRunNativeCallsTestRunInt32Select2Test,
    UniquePtrRunNativeCallsTestRunInt32Select3Test, UniquePtrRunNativeCallsTestRunInt32Select45Test,
    UniquePtrRunNativeCallsTestRunInt32Select4Test, UniquePtrRunNativeCallsTestRunInt32Select5Test,
    UniquePtrRunNativeCallsTestRunInt32Select62Test, UniquePtrRunNativeCallsTestRunInt32Select63Test,
    UniquePtrRunNativeCallsTestRunInt32Select6Test, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs0Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs10Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs11Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs12Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs13Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs14Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs15Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs16Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs17Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs18Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs19Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs1Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs2Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs3Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs4Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs5Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs6Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs7Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs8Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs9Test,
    UniquePtrRunNativeCallsTestRunInt32SubAllAllocatableSingleTest,
    UniquePtrRunNativeCallsTestRunInt32WeightedSum11Test, UniquePtrRunNativeCallsTestRunInt32WeightedSum17Test,
    UniquePtrRunNativeCallsTestRunInt32WeightedSum19Test, UniquePtrRunNativeCallsTestRunInt32WeightedSum1Test,
    UniquePtrRunNativeCallsTestRunInt32WeightedSum2Test, UniquePtrRunNativeCallsTestRunInt32WeightedSum3Test,
    UniquePtrRunNativeCallsTestRunInt32WeightedSum4Test, UniquePtrRunNativeCallsTestRunInt32WeightedSum5Test,
    UniquePtrRunNativeCallsTestRunInt32WeightedSum7Test, UniquePtrRunNativeCallsTestRunInt32WeightedSum9Test,
    UniquePtrRunNativeCallsTestRunStackSlotFloat32Test, UniquePtrRunNativeCallsTestRunStackSlotFloat64Test,
    UniquePtrRunNativeCallsTestRunStackSlotInt32Test, UniquePtrRunNativeCallsTestRunStackSlotInt64Test, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorRegister, VectorXMMRegister};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEqImpl, check, check_eq, check_not_null, cmp_le_impl_i32, v8_fatal};
use crate::src::base::overflowing_math::add_with_wraparound_isize;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineSemantic, MachineType, element_size_log2_of, is_floating_point,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilderLocationSignature, SignatureBuilderMachineSignature};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    DOUBLE_SIZE, INVALID_WASM_SIGNATURE_HASH, SYSTEM_POINTER_SIZE, js_parameter_count, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_ge_impl_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::{HeapObject, is_code_heap_object};
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::src::wasm::wasm_linkage::LinkageAllocator;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, machine_type_for_c_f32, machine_type_for_c_f64, machine_type_for_c_i32_i32, machine_type_for_c_isize,
};
use crate::test_::common::call_tester::{CallHelper, CodeRunner};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{BufferedRawMachineAssemblerTester, Call_2, Construct_3, Return};
use crate::test_::unittests::compiler::graph_and_builders::GraphAndBuilders;
use crate::test_::unittests::copies::test_::common::c_signature::CSignatureOf;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Picks a representative pair of integers from the given range.
/// If there are less than {max_pairs} possible pairs, do them all, otherwise try
/// to select a representative set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pairs {
    pub range: i32,
    pub codes: *const i32,
    pub max_pairs: i32,
    pub counter: i32,
}

impl Pairs {
    #[inline]
    pub unsafe fn new(max_pairs: i32, range: i32, codes: *const i32) -> Self {
        let mut this = Self { range, codes, max_pairs: 0, counter: 0 };
        this.max_pairs = max_pairs.min(this.range.wrapping_mul(this.range));
        this.counter = 0;
        this
    }

    #[inline]
    pub unsafe fn more(this: *mut Self) -> bool { (*this).counter < (*this).max_pairs }

    #[inline]
    pub unsafe fn next(this: *mut Self, r0: *mut i32, r1: *mut i32, same_is_ok: bool) {
        loop {
            // Find the next pair.
            if Self::exhaustive(this) {
                *r0 = *(*this).codes.offset(rt::rem((*this).counter, (*this).range) as isize);
                *r1 = *(*this).codes.offset(rt::div((*this).counter, (*this).range) as isize);
            } else {
                // Try each integer at least once for both r0 and r1.
                let index = (*this).counter / 2;
                if ((*this).counter & 1) != 0 {
                    *r0 = *(*this).codes.offset(rt::rem(index, (*this).range) as isize);
                    *r1 = *(*this).codes.offset(rt::div(index, (*this).range) as isize);
                } else {
                    *r1 = *(*this).codes.offset(rt::rem(index, (*this).range) as isize);
                    *r0 = *(*this).codes.offset(rt::div(index, (*this).range) as isize);
                }
            }
            (*this).counter = (*this).counter.wrapping_add(1);
            if same_is_ok || *r0 != *r1 {
                break;
            }
            if (*this).counter == (*this).max_pairs {
                // For the last hurrah, reg#0 with reg#n-1
                *r0 = *(*this).codes.add(0);
                *r1 = *(*this).codes.offset((*this).range.wrapping_sub(1) as isize);
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn exhaustive(this: *mut Self) -> bool { (*this).max_pairs == (*this).range.wrapping_mul((*this).range) }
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
                RegisterConfiguration::num_allocatable_general_registers(RegisterConfiguration::default()),
                RegisterConfiguration::allocatable_general_codes(RegisterConfiguration::default()),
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
                RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::default()),
                RegisterConfiguration::allocatable_double_codes(RegisterConfiguration::default()),
            ),
        }
    }
}

/// Helper for allocating either an GP or FP reg, or the next stack slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocator {
    pub gp: VectorRegister,
    pub fp: VectorXMMRegister,
    pub reg_allocator: UniquePtrLinkageAllocator,
    pub stack_offset: i32,
}

impl Allocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrLinkageAllocator::destroy_3(&raw mut (*this).reg_allocator);
        VectorXMMRegister::destroy(&raw mut (*this).fp);
        VectorRegister::destroy(&raw mut (*this).gp);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, gp: *mut i32, gpc: i32, fp: *mut i32, fpc: i32) {
        (*this).gp = VectorRegister::new();
        (*this).fp = VectorXMMRegister::new();
        (*this).reg_allocator = UniquePtrLinkageAllocator::new();
        (*this).stack_offset = 0;
        for i in 0..gpc {
            VectorRegister::push_back_move_move_4(
                &raw mut (*this).gp,
                RegisterBase::<Register>::from_code(*gp.offset(i as isize) as i8),
            );
        }
        for i in 0..fpc {
            VectorXMMRegister::push_back_move_move_4(
                &raw mut (*this).fp,
                RegisterBase::<XMMRegister>::from_code(*fp.offset(i as isize) as i8),
            );
        }
        Self::reset(this);
    }

    #[inline]
    pub unsafe fn stack_offset(this: *const Self) -> i32 { (*this).stack_offset }

    #[inline]
    pub unsafe fn next(this: *mut Self, type_: MachineType) -> LinkageLocation {
        if is_floating_point(type_.representation()) {
            // Allocate a floating point register/stack location.
            if LinkageAllocator::can_allocate_fp((*this).reg_allocator.arrow(), type_.representation()) {
                let code = LinkageAllocator::next_fp_reg((*this).reg_allocator.arrow(), type_.representation());
                LinkageLocation::for_register(code, type_)
            } else {
                let offset: i32 = -1 - (*this).stack_offset;
                (*this).stack_offset = (*this).stack_offset.wrapping_add(Self::stack_words(this, type_));
                LinkageLocation::for_caller_frame_slot(offset, type_)
            }
        } else {
            // Allocate a general purpose register/stack location.
            if LinkageAllocator::can_allocate_gp((*this).reg_allocator.arrow()) {
                let code = LinkageAllocator::next_gp_reg((*this).reg_allocator.arrow());
                LinkageLocation::for_register(code, type_)
            } else {
                let offset: i32 = -1 - (*this).stack_offset;
                (*this).stack_offset = (*this).stack_offset.wrapping_add(Self::stack_words(this, type_));
                LinkageLocation::for_caller_frame_slot(offset, type_)
            }
        }
    }

    #[inline]
    pub unsafe fn stack_words(this: *mut Self, type_: MachineType) -> i32 {
        let size: i32 = 1i32.wrapping_shl(element_size_log2_of(type_.representation()) as u32);
        if size <= SYSTEM_POINTER_SIZE { 1 } else { size / SYSTEM_POINTER_SIZE }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).stack_offset = 0;
        UniquePtrLinkageAllocator::reset_ptr(
            &raw mut (*this).reg_allocator,
            rt::new_at(
                rt::operator_new(size_of::<LinkageAllocator>()) as *mut LinkageAllocator,
                LinkageAllocator::new(
                    VectorRegister::data(&raw mut (*this).gp),
                    VectorRegister::size(&raw const (*this).gp) as i32,
                    VectorXMMRegister::data(&raw mut (*this).fp),
                    VectorXMMRegister::size(&raw const (*this).fp) as i32,
                    std::ptr::null::<XMMRegister>(),
                    0,
                ),
            ),
        );
    }
}

impl rt::Destroy for Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Allocator) { Allocator::destroy(this) }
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
    pub unsafe fn create(this: *mut Self, zone: *mut Zone, msig: *mut Signature<MachineType>) -> *mut CallDescriptor {
        Allocator::reset((*this).rets);
        Allocator::reset((*this).params);
        let mut locations = SignatureBuilderLocationSignature::new(
            zone,
            Signature::<MachineType>::return_count(msig),
            Signature::<MachineType>::parameter_count(msig),
        );
        // Add return location(s).
        let return_count = locations.return_count as i32;
        for i in 0..return_count {
            SignatureBuilderLocationSignature::add_return_location_signature(
                &raw mut locations,
                Allocator::next((*this).rets, Signature::<MachineType>::get_return(msig, i as usize)),
            );
        }
        // Add register and/or stack parameter(s).
        let parameter_count = Signature::<MachineType>::parameter_count(msig) as i32;
        for i in 0..parameter_count {
            SignatureBuilderLocationSignature::add_param_location_signature(
                &raw mut locations,
                Allocator::next((*this).params, Signature::<MachineType>::get_param(msig, i as usize)),
            );
        }
        let callee_save_registers = RegListBase::<Register>::new();
        let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::for_any_register(MachineType::None_());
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
        Zone::make_call_descriptor_2(
            zone,
            CallDescriptorKind::CallCodeObject,
            CODE_ENTRYPOINT_TAG_FOR_TESTING,
            target_type,
            target_loc,
            SignatureBuilderLocationSignature::get(&raw const locations),
            stack_param_count as usize,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            callee_save_registers,
            callee_save_fp_registers,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            c"c-call".as_ptr(),
            RegListBase::<Register>::new(),
            0,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }
}

pub const MAX_PARAM_COUNT: i32 = 64;

pub static INT_TYPES: rt::Global<[MachineType; (MAX_PARAM_COUNT + 1) as usize]> = rt::Global::new([
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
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
            Self { base: Signature::<MachineType>::new(1, param_count as usize, INT_TYPES.p() as *const MachineType) };
        let _cmp = cmp_ge_impl_i32(MAX_PARAM_COUNT, param_count);
        rt::check!(_cmp, v8_fatal, c"kMaxParamCount >= param_count");
        this
    }
}

pub unsafe fn compile_graph(
    isolate: *mut Isolate,
    name: *const i8,
    call_descriptor: *mut CallDescriptor,
    graph: *mut TFGraph,
    schedule: *mut Schedule,
) -> Handle<Code> {
    rt::object!(
        info = OptimizedCompilationInfo::construct(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData
            },
            TFGraph::zone(graph),
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId
        )
    );
    let code = Pipeline::generate_code_for_testing_with_call_descriptor(
        info,
        isolate,
        call_descriptor,
        graph,
        &AssemblerOptions::default(isolate),
        schedule,
    )
    .to_handle_checked();
    code
}

pub unsafe fn wrap_with_c_function(
    isolate: *mut Isolate,
    inner: Handle<Code>,
    call_descriptor: *mut CallDescriptor,
) -> DirectHandle<Code> {
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"WrapWithCFunction".as_ptr()));
    let param_count = CallDescriptor::parameter_count(call_descriptor) as i32;
    rt::local!(caller = GraphAndBuilders::construct(zone));
    let b = caller;
    let start = TFGraph::new_node_2(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::start(GraphAndBuilders::common(b), param_count.wrapping_add(3)),
    );
    TFGraph::set_start(GraphAndBuilders::graph(b), start);
    let target = TFGraph::new_node_2(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::heap_constant(
            GraphAndBuilders::common(b),
            &Handle::<HeapObject>::from_handle::<Code>(inner),
        ),
    );
    // Add arguments to the call.
    let args = Zone::allocate_array::<*mut Node>(zone, param_count.wrapping_add(3) as usize);
    let mut index: i32 = 0;
    let v = index;
    index = v.wrapping_add(1);
    *args.offset(v as isize) = target;
    for i in 0..param_count {
        *args.offset(index as isize) = TFGraph::new_node_operator_node(
            GraphAndBuilders::graph(b),
            CommonOperatorBuilder::parameter(GraphAndBuilders::common(b), i, std::ptr::null::<i8>()),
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
    let call = TFGraph::new_node_with_input_count(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::call(GraphAndBuilders::common(b), call_descriptor),
        param_count.wrapping_add(3),
        args,
        false,
    );
    let zero = TFGraph::new_node_2(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::int32_constant(GraphAndBuilders::common(b), 0),
    );
    let ret_ = TFGraph::new_node_node_node_node_16(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::return_(GraphAndBuilders::common(b), 1),
        zero,
        call,
        call,
        start,
    );
    TFGraph::set_end(GraphAndBuilders::graph(b), ret_);
    let msig = CallDescriptor::get_machine_signature(call_descriptor, zone);
    let cdesc = Linkage::get_simplified_c_descriptor(
        zone,
        msig,
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::InitializeRootRegister),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
    );
    DirectHandle::from_handle(compile_graph(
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
    pub count: i32,
    pub seed: i32,
    pub input: [CType; ARGS_BUFFER_MAX_PARAM_COUNT as usize],
    pub output: CType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgsBufferSig<CType> {
    pub base: Signature<MachineType>,
    pub _of: std::marker::PhantomData<CType>,
}

impl<CType: Copy> ArgsBufferSig<CType> {
    #[inline]
    pub unsafe fn new(param_count: i32) -> Self
    where
        ArgsBuffer<CType>: MachTypes,
    {
        let this = Self {
            base: Signature::<MachineType>::new(
                1,
                param_count as usize,
                <ArgsBuffer<CType> as MachTypes>::mach_types(),
            ),
            _of: std::marker::PhantomData,
        };
        let _cmp = cmp_ge_impl_i32(ARGS_BUFFER_MAX_PARAM_COUNT, param_count);
        rt::check!(_cmp, v8_fatal, c"kMaxParamCount >= param_count");
        this
    }
}

pub const ARGS_BUFFER_MAX_PARAM_COUNT: i32 = 64;

impl<CType: Copy> ArgsBuffer<CType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, count: i32, seed: i32)
    where
        Self: Mutate,
    {
        (*this).count = count;
        (*this).seed = seed;
        // initialize the buffer with "seed 0"
        (*this).seed = 0;
        <Self as Mutate>::mutate(this);
        (*this).seed = seed;
    }
}

impl ArgsBuffer<f64> {
    #[inline]
    pub unsafe fn mach_types() -> *mut MachineType {
        let t = machine_type_for_c_f64();
        if MACH_TYPES_TYPES_F64_GUARD.begin() {
            *MACH_TYPES_TYPES_F64.p() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            MACH_TYPES_TYPES_F64_GUARD.end();
        }
        MACH_TYPES_TYPES_F64.p() as *mut MachineType
    }

    #[inline]
    pub unsafe fn make_constant_f64(this: *mut Self, raw: *mut RawMachineAssembler, value: f64) -> *mut Node {
        RawMachineAssembler::float64_constant(raw, value)
    }

    #[inline]
    pub unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        let offset = RawMachineAssembler::int32_constant(raw, index.wrapping_mul(size_of::<f64>() as i32));
        RawMachineAssembler::load_with_index(raw, machine_type_for_c_f64(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        let base = RawMachineAssembler::pointer_constant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::int32_constant(raw, 0);
        RawMachineAssembler::store_node(
            raw,
            machine_type_for_c_f64().representation(),
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(this: *mut Self) {
        let base: f64 = -111.25 * (*this).seed as f64;
        let mut j: i32 = 0;
        while j < (*this).count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *(&raw mut (*this).input as *mut f64).offset(j as isize) =
                256.0 + base + j as f64 + (*this).seed.wrapping_mul(13) as f64;
            j += 1;
        }
        (*this).output = f64::NAN;
        (*this).seed = (*this).seed.wrapping_add(1);
    }
}

impl ArgsBuffer<f32> {
    #[inline]
    pub unsafe fn mach_types() -> *mut MachineType {
        let t = machine_type_for_c_f32();
        if MACH_TYPES_TYPES_F32_GUARD.begin() {
            *MACH_TYPES_TYPES_F32.p() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            MACH_TYPES_TYPES_F32_GUARD.end();
        }
        MACH_TYPES_TYPES_F32.p() as *mut MachineType
    }

    #[inline]
    pub unsafe fn make_constant_f32(this: *mut Self, raw: *mut RawMachineAssembler, value: f32) -> *mut Node {
        RawMachineAssembler::float32_constant(raw, value)
    }

    #[inline]
    pub unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        let offset = RawMachineAssembler::int32_constant(raw, index.wrapping_mul(size_of::<f32>() as i32));
        RawMachineAssembler::load_with_index(raw, machine_type_for_c_f32(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        let base = RawMachineAssembler::pointer_constant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::int32_constant(raw, 0);
        RawMachineAssembler::store_node(
            raw,
            machine_type_for_c_f32().representation(),
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(this: *mut Self) {
        let base: f64 = -33.25 * (*this).seed as f64;
        let mut j: i32 = 0;
        while j < (*this).count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *(&raw mut (*this).input as *mut f32).offset(j as isize) =
                (256.0 + base + j as f64 + (*this).seed.wrapping_mul(13) as f64) as f32;
            j += 1;
        }
        (*this).output = f32::NAN;
        (*this).seed = (*this).seed.wrapping_add(1);
    }
}

impl ArgsBuffer<isize> {
    #[inline]
    pub unsafe fn mach_types() -> *mut MachineType {
        let t = machine_type_for_c_isize();
        if MACH_TYPES_TYPES_ISIZE_GUARD.begin() {
            *MACH_TYPES_TYPES_ISIZE.p() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            MACH_TYPES_TYPES_ISIZE_GUARD.end();
        }
        MACH_TYPES_TYPES_ISIZE.p() as *mut MachineType
    }

    #[inline]
    pub unsafe fn make_constant_isize(this: *mut Self, raw: *mut RawMachineAssembler, value: isize) -> *mut Node {
        RawMachineAssembler::int64_constant(raw, value)
    }

    #[inline]
    pub unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        let offset = RawMachineAssembler::int32_constant(raw, index.wrapping_mul(size_of::<isize>() as i32));
        RawMachineAssembler::load_with_index(raw, machine_type_for_c_isize(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        let base = RawMachineAssembler::pointer_constant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::int32_constant(raw, 0);
        RawMachineAssembler::store_node(
            raw,
            machine_type_for_c_isize().representation(),
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(this: *mut Self) {
        let base = 11111111111111111u64.wrapping_mul((*this).seed as u64) as usize;
        let mut j: i32 = 0;
        while j < (*this).count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *(&raw mut (*this).input as *mut isize).offset(j as isize) = 256usize
                .wrapping_add(base)
                .wrapping_add(j as usize)
                .wrapping_add((*this).seed.wrapping_mul(13) as usize)
                as isize;
            j += 1;
        }
        (*this).output = -1;
        (*this).seed = (*this).seed.wrapping_add(1);
    }
}

pub static MACH_TYPES_TYPES_F32: rt::Global<[MachineType; (ARGS_BUFFER_MAX_PARAM_COUNT + 1) as usize]> =
    rt::Global::zeroed();

pub static MACH_TYPES_TYPES_F64: rt::Global<[MachineType; (ARGS_BUFFER_MAX_PARAM_COUNT + 1) as usize]> =
    rt::Global::zeroed();

pub static MACH_TYPES_TYPES_ISIZE: rt::Global<[MachineType; (ARGS_BUFFER_MAX_PARAM_COUNT + 1) as usize]> =
    rt::Global::zeroed();

pub static MACH_TYPES_TYPES_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static MACH_TYPES_TYPES_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static MACH_TYPES_TYPES_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ArgsBuffer<i32> {
    #[inline]
    pub unsafe fn make_constant(this: *mut Self, raw: *mut RawMachineAssembler, value: i32) -> *mut Node {
        RawMachineAssembler::int32_constant(raw, value)
    }

    #[inline]
    pub unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        let offset = RawMachineAssembler::int32_constant(raw, index.wrapping_mul(size_of::<i32>() as i32));
        RawMachineAssembler::load_with_index(raw, machine_type_for_c_i32_i32(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        let base = RawMachineAssembler::pointer_constant(raw, &raw mut (*this).output as *mut rt::c_void);
        let offset = RawMachineAssembler::int32_constant(raw, 0);
        RawMachineAssembler::store_node(
            raw,
            machine_type_for_c_i32_i32().representation(),
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(this: *mut Self) {
        let base: u32 = 1111111111u32.wrapping_mul((*this).seed as u32);
        let mut j: i32 = 0;
        while j < (*this).count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *(&raw mut (*this).input as *mut i32).offset(j as isize) =
                256u32.wrapping_add(base).wrapping_add(j as u32).wrapping_add((*this).seed.wrapping_mul(13) as u32)
                    as i32;
            j += 1;
        }
        (*this).output = -1;
        (*this).seed = (*this).seed.wrapping_add(1);
    }
}

pub trait MachTypes: Sized {
    unsafe fn mach_types() -> *mut MachineType;
}

impl MachTypes for ArgsBuffer<f64> {
    #[inline(always)]
    unsafe fn mach_types() -> *mut MachineType { ArgsBuffer::<f64>::mach_types() }
}

impl MachTypes for ArgsBuffer<f32> {
    #[inline(always)]
    unsafe fn mach_types() -> *mut MachineType { ArgsBuffer::<f32>::mach_types() }
}

impl MachTypes for ArgsBuffer<isize> {
    #[inline(always)]
    unsafe fn mach_types() -> *mut MachineType { ArgsBuffer::<isize>::mach_types() }
}

pub trait MakeConstant<CType>: Sized {
    unsafe fn make_constant(this: *mut Self, raw: *mut RawMachineAssembler, value: CType) -> *mut Node;
}

impl MakeConstant<i32> for ArgsBuffer<i32> {
    #[inline(always)]
    unsafe fn make_constant(this: *mut Self, raw: *mut RawMachineAssembler, value: i32) -> *mut Node {
        ArgsBuffer::<i32>::make_constant(this, raw, value)
    }
}

impl MakeConstant<isize> for ArgsBuffer<isize> {
    #[inline(always)]
    unsafe fn make_constant(this: *mut Self, raw: *mut RawMachineAssembler, value: isize) -> *mut Node {
        ArgsBuffer::<isize>::make_constant_isize(this, raw, value)
    }
}

impl MakeConstant<f32> for ArgsBuffer<f32> {
    #[inline(always)]
    unsafe fn make_constant(this: *mut Self, raw: *mut RawMachineAssembler, value: f32) -> *mut Node {
        ArgsBuffer::<f32>::make_constant_f32(this, raw, value)
    }
}

impl MakeConstant<f64> for ArgsBuffer<f64> {
    #[inline(always)]
    unsafe fn make_constant(this: *mut Self, raw: *mut RawMachineAssembler, value: f64) -> *mut Node {
        ArgsBuffer::<f64>::make_constant_f64(this, raw, value)
    }
}

pub trait LoadInput: Sized {
    unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node;
}

impl LoadInput for ArgsBuffer<f64> {
    #[inline(always)]
    unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        ArgsBuffer::<f64>::load_input(this, raw, base, index)
    }
}

impl LoadInput for ArgsBuffer<f32> {
    #[inline(always)]
    unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        ArgsBuffer::<f32>::load_input(this, raw, base, index)
    }
}

impl LoadInput for ArgsBuffer<i32> {
    #[inline(always)]
    unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        ArgsBuffer::<i32>::load_input(this, raw, base, index)
    }
}

impl LoadInput for ArgsBuffer<isize> {
    #[inline(always)]
    unsafe fn load_input(this: *mut Self, raw: *mut RawMachineAssembler, base: *mut Node, index: i32) -> *mut Node {
        ArgsBuffer::<isize>::load_input(this, raw, base, index)
    }
}

pub trait StoreOutput: Sized {
    unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node;
}

impl StoreOutput for ArgsBuffer<f64> {
    #[inline(always)]
    unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        ArgsBuffer::<f64>::store_output(this, raw, value)
    }
}

impl StoreOutput for ArgsBuffer<f32> {
    #[inline(always)]
    unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        ArgsBuffer::<f32>::store_output(this, raw, value)
    }
}

impl StoreOutput for ArgsBuffer<i32> {
    #[inline(always)]
    unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        ArgsBuffer::<i32>::store_output(this, raw, value)
    }
}

impl StoreOutput for ArgsBuffer<isize> {
    #[inline(always)]
    unsafe fn store_output(this: *mut Self, raw: *mut RawMachineAssembler, value: *mut Node) -> *mut Node {
        ArgsBuffer::<isize>::store_output(this, raw, value)
    }
}

pub trait Mutate: Sized {
    unsafe fn mutate(this: *mut Self);
}

impl Mutate for ArgsBuffer<i32> {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self) { ArgsBuffer::<i32>::mutate(this) }
}

impl Mutate for ArgsBuffer<isize> {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self) { ArgsBuffer::<isize>::mutate(this) }
}

impl Mutate for ArgsBuffer<f32> {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self) { ArgsBuffer::<f32>::mutate(this) }
}

impl Mutate for ArgsBuffer<f64> {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self) { ArgsBuffer::<f64>::mutate(this) }
}

pub unsafe fn param_count(call_descriptor: *mut CallDescriptor) -> i32 {
    CallDescriptor::parameter_count(call_descriptor) as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Computer<CType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CType>,
}

impl<CType: Copy> Computer<CType> {
    #[inline]
    pub unsafe fn run(
        isolate: *mut Isolate,
        desc: *mut CallDescriptor,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut CType) -> CType>,
        seed: i32,
    ) where
        ArgsBuffer<CType>: Mutate + MakeConstant<CType> + StoreOutput + LoadInput,
        CType: CmpEqImpl<CType>,
    {
        let num_params = param_count(desc);
        let _cmp = cmp_le_impl_i32(num_params, MAX_PARAM_COUNT);
        rt::check!(_cmp, v8_fatal, c"num_params <= kMaxParamCount");
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle<Code> = {
            // Build the graph for the computation.
            rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Run".as_ptr()));
            rt::local!(graph = TFGraph::construct(zone));
            rt::local!(
                raw = RawMachineAssembler::construct(
                    isolate,
                    graph,
                    desc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::NO_FLAGS,
                    AlignmentRequirements::full_unaligned_access_support()
                )
            );
            rt::known(build)(desc, raw);
            compile_graph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::export_for_test(raw))
        };
        rt::local!(csig = CSignatureOf::construct());
        rt::local!(io = ArgsBuffer::<CType>::construct(num_params, seed));
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Run".as_ptr()));
                rt::local!(graph = TFGraph::construct(zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    zone,
                    &raw const (*csig).base.base,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::InitializeRootRegister,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                );
                rt::local!(
                    raw = RawMachineAssembler::construct(
                        isolate,
                        graph,
                        cdesc,
                        MachineType::PointerRepresentation(),
                        MachineOperatorBuilder::NO_FLAGS,
                        AlignmentRequirements::full_unaligned_access_support()
                    )
                );
                let target = RawMachineAssembler::heap_constant(raw, Handle::<HeapObject>::from_handle::<Code>(inner));
                let inputs = Zone::allocate_array::<*mut Node>(zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize) = <ArgsBuffer<CType> as MakeConstant<CType>>::make_constant(
                        io,
                        raw,
                        *(&raw mut (*io).input as *mut CType).offset(i as isize),
                    );
                }
                let call = RawMachineAssembler::call_n(raw, desc, input_count, inputs);
                <ArgsBuffer<CType> as StoreOutput>::store_output(io, raw, call);
                RawMachineAssembler::return_(raw, RawMachineAssembler::int32_constant(raw, seed));
                DirectHandle::<Code>::from_handle(compile_graph(
                    isolate,
                    c"Compute-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::export_for_test(raw),
                ))
            };
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, &raw mut (*csig).base.base));
            // Run the code, checking it against the reference.
            let expected: CType = rt::known(compute)(desc, &raw mut (*io).input as *mut CType);
            let check_seed = CallHelper::<i32>::call(runnable as *mut CallHelper<i32>);
            check_eq!(seed, check_seed, c"seed == check_seed");
            let _cmp = <CType as CmpEqImpl<CType>>::cmp_eq_impl(expected, (*io).output);
            rt::check!(_cmp, v8_fatal, c"expected == io.output");
        }
        {
            // buffer mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that loads from {input}.
                rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Run".as_ptr()));
                rt::local!(graph = TFGraph::construct(zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    zone,
                    &raw const (*csig).base.base,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::InitializeRootRegister,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                );
                rt::local!(
                    raw = RawMachineAssembler::construct(
                        isolate,
                        graph,
                        cdesc,
                        MachineType::PointerRepresentation(),
                        MachineOperatorBuilder::NO_FLAGS,
                        AlignmentRequirements::full_unaligned_access_support()
                    )
                );
                let base = RawMachineAssembler::pointer_constant(raw, &raw mut (*io).input as *mut rt::c_void);
                let target = RawMachineAssembler::heap_constant(raw, Handle::<HeapObject>::from_handle::<Code>(inner));
                let inputs = Zone::allocate_array::<*mut Node>(zone, (MAX_PARAM_COUNT + 1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize) = target;
                for i in 0..num_params {
                    *inputs.offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize) = <ArgsBuffer<CType> as LoadInput>::load_input(io, raw, base, i);
                }
                let call = RawMachineAssembler::call_n(raw, desc, input_count, inputs);
                <ArgsBuffer<CType> as StoreOutput>::store_output(io, raw, call);
                RawMachineAssembler::return_(raw, RawMachineAssembler::int32_constant(raw, seed));
                DirectHandle::<Code>::from_handle(compile_graph(
                    isolate,
                    c"Compute-wrapper".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::export_for_test(raw),
                ))
            };
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, &raw mut (*csig).base.base));
            // Run the code, checking it against the reference.
            for _ in 0..5i32 {
                let expected: CType = rt::known(compute)(desc, &raw mut (*io).input as *mut CType);
                let check_seed = CallHelper::<i32>::call(runnable as *mut CallHelper<i32>);
                check_eq!(seed, check_seed, c"seed == check_seed");
                let _cmp = <CType as CmpEqImpl<CType>>::cmp_eq_impl(expected, (*io).output);
                rt::check!(_cmp, v8_fatal, c"expected == io.output");
                <ArgsBuffer<CType> as Mutate>::mutate(io);
            }
        }
    }
}

pub unsafe fn test_int32_sub(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"TestInt32Sub".as_ptr()));
    rt::local!(inner = GraphAndBuilders::construct(zone));
    // Build the add function.
    let b = inner;
    let start =
        TFGraph::new_node_2(GraphAndBuilders::graph(b), CommonOperatorBuilder::start(GraphAndBuilders::common(b), 5));
    TFGraph::set_start(GraphAndBuilders::graph(b), start);
    let p0 = TFGraph::new_node_operator_node(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::parameter(GraphAndBuilders::common(b), 0, std::ptr::null::<i8>()),
        start,
    );
    let p1 = TFGraph::new_node_operator_node(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::parameter(GraphAndBuilders::common(b), 1, std::ptr::null::<i8>()),
        start,
    );
    let add = TFGraph::new_node_node_operator_node(
        GraphAndBuilders::graph(b),
        MachineOperatorBuilder::int32_sub(GraphAndBuilders::machine(b)),
        p0,
        p1,
    );
    let zero = TFGraph::new_node_2(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::int32_constant(GraphAndBuilders::common(b), 0),
    );
    let ret_ = TFGraph::new_node_node_node_node_16(
        GraphAndBuilders::graph(b),
        CommonOperatorBuilder::return_(GraphAndBuilders::common(b), 1),
        zero,
        add,
        start,
        start,
    );
    TFGraph::set_end(GraphAndBuilders::graph(b), ret_);
    let inner_code = compile_graph(
        isolate,
        c"Int32Sub".as_ptr(),
        desc,
        GraphAndBuilders::graph(inner),
        std::ptr::null_mut::<Schedule>(),
    );
    let wrapper = wrap_with_c_function(isolate, inner_code, desc);
    let msig = CallDescriptor::get_machine_signature(desc, zone);
    rt::local!(
        runnable = CodeRunner::construct(
            isolate,
            wrapper,
            CSignature::from_machine(zone, msig) as *mut Signature<MachineType>
        )
    );
    let range = ValueHelper::int32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = i.wrapping_sub(j);
            let result = CallHelper::<i32>::call_6::<i32>(runnable as *mut CallHelper<i32>, i, j);
            check_eq!(expected, result, c"expected == result");
        }
    }
}

pub unsafe fn copy_twenty_int32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let num_params: i32 = 20;
    rt::local!(input, [i32; 20]);
    rt::local!(output, [i32; 20]);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let inner: Handle<Code> = {
        // Writes all parameters into the output buffer.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CopyTwentyInt32".as_ptr()));
        rt::local!(graph = TFGraph::construct(zone));
        rt::local!(
            raw = RawMachineAssembler::construct(
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        let base = RawMachineAssembler::pointer_constant(raw, output as *mut rt::c_void);
        for i in 0..num_params {
            let offset = RawMachineAssembler::int32_constant(raw, i.wrapping_mul(size_of::<i32>() as i32));
            RawMachineAssembler::store_node(
                raw,
                MachineRepresentation::Word32,
                base,
                offset,
                RawMachineAssembler::parameter(raw, i as usize),
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        RawMachineAssembler::return_(raw, RawMachineAssembler::int32_constant(raw, 42));
        compile_graph(isolate, c"CopyTwentyInt32".as_ptr(), desc, graph, RawMachineAssembler::export_for_test(raw))
    };
    rt::local!(csig = CSignatureOf::construct());
    let wrapper: DirectHandle<Code> = {
        // Loads parameters from the input buffer and calls the above code.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"CopyTwentyInt32".as_ptr()));
        rt::local!(graph = TFGraph::construct(zone));
        let cdesc = Linkage::get_simplified_c_descriptor(
            zone,
            &raw const (*csig).base.base,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                CallDescriptorFlag::InitializeRootRegister,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        rt::local!(
            raw = RawMachineAssembler::construct(
                isolate,
                graph,
                cdesc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        let base = RawMachineAssembler::pointer_constant(raw, input as *mut rt::c_void);
        let target = RawMachineAssembler::heap_constant(raw, Handle::<HeapObject>::from_handle::<Code>(inner));
        let inputs = Zone::allocate_array::<*mut Node>(zone, js_parameter_count(num_params) as usize);
        let mut input_count: i32 = 0;
        let v = input_count;
        input_count = v.wrapping_add(1);
        *inputs.offset(v as isize) = target;
        for i in 0..num_params {
            let offset = RawMachineAssembler::int32_constant(raw, i.wrapping_mul(size_of::<i32>() as i32));
            *inputs.offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize) = RawMachineAssembler::load_with_index(raw, MachineType::Int32(), base, offset);
        }
        let call = RawMachineAssembler::call_n(raw, desc, input_count, inputs);
        RawMachineAssembler::return_(raw, call);
        DirectHandle::<Code>::from_handle(compile_graph(
            isolate,
            c"CopyTwentyInt32-wrapper".as_ptr(),
            cdesc,
            graph,
            RawMachineAssembler::export_for_test(raw),
        ))
    };
    rt::local!(runnable = CodeRunner::construct(isolate, wrapper, &raw mut (*csig).base.base));
    // Run the code, checking it correctly implements the memcpy.
    for i in 0..5i32 {
        let base: u32 = 1111111111u32.wrapping_mul(i as u32);
        for j in 0..num_params {
            *(input as *mut i32).offset(j as isize) = (base as i32).wrapping_add(13 * j);
        }
        rt::memset_inline(output as *mut rt::c_void, 0i32, size_of::<[i32; 20]>());
        check_eq!(42, CallHelper::<i32>::call(runnable as *mut CallHelper<i32>), c"42 == runnable.Call()");
        for j in 0..num_params {
            check_eq!(
                *(input as *mut i32).offset(j as isize),
                *(output as *mut i32).offset(j as isize),
                c"input[j] == output[j]"
            );
        }
    }
}

pub unsafe fn test_run_int32_sub_with_ret(isolate: *mut Isolate, retreg: i32) {
    let mut sig = Int32Signature::new(2);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"Test_RunInt32SubWithRet".as_ptr()));
    let mut pairs = RegisterPairs::new();
    while Pairs::more(&raw mut pairs.base) {
        let mut parray = rt::room!([i32; 2]);
        let mut rarray: [i32; 1] = [retreg];
        Pairs::next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
        rt::object!(params = Allocator::construct(&raw mut parray as *mut i32, 2, std::ptr::null_mut::<i32>(), 0));
        rt::object!(rets = Allocator::construct(&raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
        let mut config = RegisterConfig::new(params, rets);
        test_int32_sub(
            isolate,
            RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>),
        );
    }
}

pub unsafe fn run_computation<CType: Copy>(
    isolate: *mut Isolate,
    desc: *mut CallDescriptor,
    build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
    compute: Option<unsafe fn(*mut CallDescriptor, *mut CType) -> CType>,
    seed: i32,
) where
    ArgsBuffer<CType>: Mutate + MakeConstant<CType> + StoreOutput + LoadInput,
    CType: CmpEqImpl<CType>,
{
    Computer::<CType>::run(isolate, desc, build, compute, seed);
}

pub static COEFF: rt::Global<[u32; 31]> = rt::Global::new([
    1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103, 107,
    109, 113,
]);

pub unsafe fn build_int32_weighted_sum(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    let mut result = RawMachineAssembler::int32_constant(raw, 0);
    let mut i: i32 = 0;
    while i < param_count(desc) {
        let term = RawMachineAssembler::int32_mul(
            raw,
            RawMachineAssembler::parameter(raw, i as usize),
            RawMachineAssembler::int32_constant(raw, *(COEFF.p() as *mut u32).offset(i as isize) as i32),
        );
        result = RawMachineAssembler::int32_add(raw, result, term);
        i += 1;
    }
    RawMachineAssembler::return_(raw, result);
}

pub unsafe fn compute_int32_weighted_sum(desc: *mut CallDescriptor, input: *mut i32) -> i32 {
    let mut result: u32 = 0;
    for i in 0..param_count(desc) {
        result = result
            .wrapping_add((*input.offset(i as isize) as u32).wrapping_mul(*(COEFF.p() as *mut u32).offset(i as isize)));
    }
    result as i32
}

pub unsafe fn test_int32_weighted_sum_of_size(isolate: *mut Isolate, count: i32) {
    let mut sig = Int32Signature::new(count);
    for p0 in 0..NUM_REGISTERS as i32 {
        if RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), p0) {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"Test_Int32_WeightedSum_of_size".as_ptr()));
            let mut parray: [i32; 1] = [p0];
            let mut rarray: [i32; 1] =
                [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
            rt::object!(params = Allocator::construct(&raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
            rt::object!(rets = Allocator::construct(&raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            run_computation::<i32>(
                isolate,
                desc,
                Some(build_int32_weighted_sum),
                Some(compute_int32_weighted_sum),
                257i32.wrapping_add(count),
            );
        }
    }
}

pub unsafe fn build_select_0(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 0));
}

pub unsafe fn build_select_11(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 11));
}

pub unsafe fn build_select_15(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 15));
}

pub unsafe fn build_select_19(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 19));
}

pub unsafe fn build_select_1(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 1));
}

pub unsafe fn build_select_2(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 2));
}

pub unsafe fn build_select_3(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 3));
}

pub unsafe fn build_select_45(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 45));
}

pub unsafe fn build_select_4(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 4));
}

pub unsafe fn build_select_5(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 5));
}

pub unsafe fn build_select_62(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 62));
}

pub unsafe fn build_select_63(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 63));
}

pub unsafe fn build_select_6(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, 6));
}

pub unsafe fn compute_select_0_f64(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(0) }

pub unsafe fn compute_select_1_f64(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(1) }

pub unsafe fn compute_select_2_f64(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(2) }

pub unsafe fn compute_select_3_f64(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(3) }

pub unsafe fn compute_select_4_f64(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(4) }

pub unsafe fn compute_select_5_f64(desc: *mut CallDescriptor, inputs: *mut f64) -> f64 { *inputs.add(5) }

pub unsafe fn compute_select_0_f32(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(0) }

pub unsafe fn compute_select_1_f32(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(1) }

pub unsafe fn compute_select_2_f32(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(2) }

pub unsafe fn compute_select_3_f32(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(3) }

pub unsafe fn compute_select_4_f32(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(4) }

pub unsafe fn compute_select_5_f32(desc: *mut CallDescriptor, inputs: *mut f32) -> f32 { *inputs.add(5) }

pub unsafe fn compute_select_0_i32(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(0) }

pub unsafe fn compute_select_11(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(11) }

pub unsafe fn compute_select_15(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(15) }

pub unsafe fn compute_select_19(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(19) }

pub unsafe fn compute_select_1_i32(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(1) }

pub unsafe fn compute_select_2_i32(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(2) }

pub unsafe fn compute_select_3_i32(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(3) }

pub unsafe fn compute_select_45(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(45) }

pub unsafe fn compute_select_4_i32(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(4) }

pub unsafe fn compute_select_5_i32(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(5) }

pub unsafe fn compute_select_62(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(62) }

pub unsafe fn compute_select_63(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(63) }

pub unsafe fn compute_select_6(desc: *mut CallDescriptor, inputs: *mut i32) -> i32 { *inputs.add(6) }

pub unsafe fn compute_select_0_isize(desc: *mut CallDescriptor, inputs: *mut isize) -> isize { *inputs.add(0) }

pub unsafe fn compute_select_1_isize(desc: *mut CallDescriptor, inputs: *mut isize) -> isize { *inputs.add(1) }

pub unsafe fn run_select_0_f64(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_0),
        Some(compute_select_0_f64),
        (1044 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_1_f64(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_1),
        Some(compute_select_1_f64),
        (1044 + 1 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_2_f64(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 2 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_2),
        Some(compute_select_2_f64),
        (1044 + 2 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_3_f64(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 3 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_3),
        Some(compute_select_3_f64),
        (1044 + 3 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_4_f64(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 4 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_4),
        Some(compute_select_4_f64),
        (1044 + 4 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_5_f64(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 5 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_5),
        Some(compute_select_5_f64),
        (1044 + 5 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_0_f32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_0),
        Some(compute_select_0_f32),
        (1044 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_1_f32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_1),
        Some(compute_select_1_f32),
        (1044 + 1 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_2_f32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 2 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_2),
        Some(compute_select_2_f32),
        (1044 + 2 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_3_f32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 3 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_3),
        Some(compute_select_3_f32),
        (1044 + 3 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_4_f32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 4 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_4),
        Some(compute_select_4_f32),
        (1044 + 4 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_5_f32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 5 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_5),
        Some(compute_select_5_f32),
        (1044 + 5 + 3 * size_of::<f32>()) as i32,
    );
}

pub trait RunSelect<const WHICH: i32>: Sized {
    unsafe fn run_select(isolate: *mut Isolate, desc: *mut CallDescriptor);
}

pub unsafe fn run_select_0_i32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_0),
        Some(compute_select_0_i32),
        (1044 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_11(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 11 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_11),
        Some(compute_select_11),
        (1044 + 11 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_15(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 15 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_15),
        Some(compute_select_15),
        (1044 + 15 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_19(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 19 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_19),
        Some(compute_select_19),
        (1044 + 19 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_1_i32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_1),
        Some(compute_select_1_i32),
        (1044 + 1 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_2_i32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 2 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_2),
        Some(compute_select_2_i32),
        (1044 + 2 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_3_i32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 3 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_3),
        Some(compute_select_3_i32),
        (1044 + 3 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_45(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 45 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_45),
        Some(compute_select_45),
        (1044 + 45 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_4_i32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 4 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_4),
        Some(compute_select_4_i32),
        (1044 + 4 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_5_i32(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 5 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_5),
        Some(compute_select_5_i32),
        (1044 + 5 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_62(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 62 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_62),
        Some(compute_select_62),
        (1044 + 62 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_63(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 63 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_63),
        Some(compute_select_63),
        (1044 + 63 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_6(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 6 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_6),
        Some(compute_select_6),
        (1044 + 6 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_0_isize(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<isize>(
        isolate,
        desc,
        Some(build_select_0),
        Some(compute_select_0_isize),
        (1044 + 3 * size_of::<isize>()) as i32,
    );
}

pub unsafe fn run_select_1_isize(isolate: *mut Isolate, desc: *mut CallDescriptor) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<isize>(
        isolate,
        desc,
        Some(build_select_1),
        Some(compute_select_1_isize),
        (1044 + 1 + 3 * size_of::<isize>()) as i32,
    );
}

impl RunSelect<0> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_0_i32(isolate, desc) }
}

impl RunSelect<11> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_11(isolate, desc) }
}

impl RunSelect<15> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_15(isolate, desc) }
}

impl RunSelect<19> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_19(isolate, desc) }
}

impl RunSelect<1> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_1_i32(isolate, desc) }
}

impl RunSelect<2> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_2_i32(isolate, desc) }
}

impl RunSelect<3> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_3_i32(isolate, desc) }
}

impl RunSelect<45> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_45(isolate, desc) }
}

impl RunSelect<4> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_4_i32(isolate, desc) }
}

impl RunSelect<5> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_5_i32(isolate, desc) }
}

impl RunSelect<62> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_62(isolate, desc) }
}

impl RunSelect<63> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_63(isolate, desc) }
}

impl RunSelect<6> for *mut Isolate {
    #[inline(always)]
    unsafe fn run_select(isolate: Self, desc: *mut CallDescriptor) { run_select_6(isolate, desc) }
}

pub unsafe fn test_int32_select<const WHICH: i32>(isolate: *mut Isolate)
where
    *mut Isolate: RunSelect<WHICH>,
{
    let mut parray: [i32; 1] =
        [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
    let mut rarray: [i32; 1] =
        [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
    rt::object!(params = Allocator::construct(&raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
    rt::object!(rets = Allocator::construct(&raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
    let mut config = RegisterConfig::new(params, rets);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"Test_Int32_Select".as_ptr()));
    let mut i: i32 = WHICH + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        <*mut Isolate as RunSelect<WHICH>>::run_select(isolate, desc);
        i += 1;
    }
}

pub unsafe fn build_select_with_call_0(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    let num_params = param_count(desc);
    let _cmp = cmp_le_impl_i32(num_params, MAX_PARAM_COUNT);
    rt::check!(_cmp, v8_fatal, c"num_params <= kMaxParamCount");
    let inner: Handle<Code>;
    {
        let isolate = RawMachineAssembler::isolate(raw);
        // Build the actual select.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Build_Select_With_Call".as_ptr()));
        rt::local!(graph = TFGraph::construct(zone));
        rt::local!(
            r = RawMachineAssembler::construct(
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        RawMachineAssembler::return_(r, RawMachineAssembler::parameter(r, 0));
        inner = compile_graph(
            isolate,
            c"Select-indirection".as_ptr(),
            desc,
            graph,
            RawMachineAssembler::export_for_test(r),
        );
        check!(!inner.base.is_null(), c"!inner.is_null()");
        check!(is_code_heap_object(inner.deref().base), c"IsCode(*inner)");
    }
    // Build a call to the function that does the select.
    let target = RawMachineAssembler::heap_constant(raw, Handle::<HeapObject>::from_handle::<Code>(inner));
    let inputs = Zone::allocate_array::<*mut Node>(RawMachineAssembler::zone(raw), num_params.wrapping_add(1) as usize);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *inputs.offset(v as isize) = target;
    for i in 0..num_params {
        *inputs.offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::parameter(raw, i as usize);
    }
    let call = RawMachineAssembler::call_n(raw, desc, input_count, inputs);
    RawMachineAssembler::return_(raw, call);
}

pub unsafe fn build_select_with_call_1(desc: *mut CallDescriptor, raw: *mut RawMachineAssembler) {
    let num_params = param_count(desc);
    let _cmp = cmp_le_impl_i32(num_params, MAX_PARAM_COUNT);
    rt::check!(_cmp, v8_fatal, c"num_params <= kMaxParamCount");
    let inner: Handle<Code>;
    {
        let isolate = RawMachineAssembler::isolate(raw);
        // Build the actual select.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Build_Select_With_Call".as_ptr()));
        rt::local!(graph = TFGraph::construct(zone));
        rt::local!(
            r = RawMachineAssembler::construct(
                isolate,
                graph,
                desc,
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        RawMachineAssembler::return_(r, RawMachineAssembler::parameter(r, 1));
        inner = compile_graph(
            isolate,
            c"Select-indirection".as_ptr(),
            desc,
            graph,
            RawMachineAssembler::export_for_test(r),
        );
        check!(!inner.base.is_null(), c"!inner.is_null()");
        check!(is_code_heap_object(inner.deref().base), c"IsCode(*inner)");
    }
    // Build a call to the function that does the select.
    let target = RawMachineAssembler::heap_constant(raw, Handle::<HeapObject>::from_handle::<Code>(inner));
    let inputs = Zone::allocate_array::<*mut Node>(RawMachineAssembler::zone(raw), num_params.wrapping_add(1) as usize);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *inputs.offset(v as isize) = target;
    for i in 0..num_params {
        *inputs.offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::parameter(raw, i as usize);
    }
    let call = RawMachineAssembler::call_n(raw, desc, input_count, inputs);
    RawMachineAssembler::return_(raw, call);
}

pub unsafe fn mixed_param_test(isolate: *mut Isolate, start: i32) {
    if RegisterConfiguration::num_double_registers(RegisterConfiguration::default()) < 2 {
        return;
    }
    // Build machine signature
    let params = (MIXED_PARAM_TEST_TYPES.p() as *mut MachineType).offset(start as isize);
    let num_params = (rt::len(MIXED_PARAM_TEST_TYPES.p()) as i32).wrapping_sub(start);
    // Build call descriptor
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0),
        RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0),
        RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0)];
    rt::object!(palloc = Allocator::construct(&raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2));
    rt::object!(ralloc = Allocator::construct(&raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1));
    let mut config = RegisterConfig::new(palloc, ralloc);
    for which in 0..num_params {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"MixedParamTest".as_ptr()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut builder = SignatureBuilderMachineSignature::new(zone, 1, num_params as usize);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, *params.offset(which as isize));
        for j in 0..num_params {
            SignatureBuilderMachineSignature::add_param(&raw mut builder, *params.offset(j as isize));
        }
        let sig = SignatureBuilderMachineSignature::get(&raw const builder);
        let desc = RegisterConfig::create(&raw mut config, zone, sig);
        let select: Handle<Code> = {
            // build the select.
            rt::object!(select_zone = Zone::construct(allocator, c"MixedParamTest".as_ptr()));
            rt::local!(graph = TFGraph::construct(select_zone));
            rt::local!(
                raw = RawMachineAssembler::construct(
                    isolate,
                    graph,
                    desc,
                    MachineType::PointerRepresentation(),
                    MachineOperatorBuilder::NO_FLAGS,
                    AlignmentRequirements::full_unaligned_access_support()
                )
            );
            RawMachineAssembler::return_(raw, RawMachineAssembler::parameter(raw, which as usize));
            compile_graph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::export_for_test(raw))
        };
        {
            // call the select.
            rt::local!(bytes, [i8; DOUBLE_SIZE as usize]);
            rt::local!(output, rt::Align8<[i8; 8]>);
            let mut expected_size: i32 = 0;
            rt::local!(csig = CSignatureOf::construct());
            let wrapper: DirectHandle<Code>;
            let expected_ret: i32;
            {
                // Wrap the select code with a callable function that passes constants.
                rt::object!(wrap_zone = Zone::construct(allocator, c"MixedParamTest".as_ptr()));
                rt::local!(graph = TFGraph::construct(wrap_zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    wrap_zone,
                    &raw const (*csig).base.base,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::InitializeRootRegister,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                );
                rt::local!(
                    raw = RawMachineAssembler::construct(
                        isolate,
                        graph,
                        cdesc,
                        MachineType::PointerRepresentation(),
                        MachineOperatorBuilder::NO_FLAGS,
                        AlignmentRequirements::full_unaligned_access_support()
                    )
                );
                let target = RawMachineAssembler::heap_constant(raw, Handle::<HeapObject>::from_handle::<Code>(select));
                let inputs = Zone::allocate_array::<*mut Node>(wrap_zone, num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize) = target;
                let mut constant: isize = 0x0102030405060708;
                for i in 0..num_params {
                    let param_type = Signature::<MachineType>::get_param(sig, i as usize);
                    let mut konst: *mut Node = std::ptr::null_mut::<Node>();
                    if param_type.op_eq(MachineType::Int32()) {
                        let mut value: [i32; 1] = [constant as i32];
                        konst = RawMachineAssembler::int32_constant(raw, value[0]);
                        if i == which {
                            expected_size = 4;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 4i32 as usize);
                        }
                    }
                    if param_type.op_eq(MachineType::Int64()) {
                        let mut value: [isize; 1] = [constant];
                        konst = RawMachineAssembler::int64_constant(raw, value[0]);
                        if i == which {
                            expected_size = 8;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 8i32 as usize);
                        }
                    }
                    if param_type.op_eq(MachineType::Float32()) {
                        let mut value: [f32; 1] = [constant as f32];
                        konst = RawMachineAssembler::float32_constant(raw, value[0]);
                        if i == which {
                            expected_size = 4;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 4i32 as usize);
                        }
                    }
                    if param_type.op_eq(MachineType::Float64()) {
                        let mut value: [f64; 1] = [constant as f64];
                        konst = RawMachineAssembler::float64_constant(raw, value[0]);
                        if i == which {
                            expected_size = 8;
                            rt::memcpy(bytes as *mut rt::c_void, &raw mut value as *const rt::c_void, 8i32 as usize);
                        }
                    }
                    check_not_null!(konst, c"(konst) != nullptr");
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    *inputs.offset(v_2 as isize) = konst;
                    let increment: isize = 0x1010101010101010;
                    constant = add_with_wraparound_isize(constant, increment);
                }
                let call = RawMachineAssembler::call_n(raw, desc, input_count, inputs);
                RawMachineAssembler::store_to_pointer(
                    raw,
                    &raw mut (*output).0 as *mut rt::c_void,
                    Signature::<MachineType>::get_return(sig, 0).representation(),
                    call,
                );
                expected_ret = constant as i32;
                RawMachineAssembler::return_(raw, RawMachineAssembler::int32_constant(raw, expected_ret));
                wrapper = DirectHandle::<Code>::from_handle(compile_graph(
                    isolate,
                    c"Select-mixed-wrapper-const".as_ptr(),
                    cdesc,
                    graph,
                    RawMachineAssembler::export_for_test(raw),
                ));
            }
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, &raw mut (*csig).base.base));
            check_eq!(
                expected_ret,
                CallHelper::<i32>::call(runnable as *mut CallHelper<i32>),
                c"expected_ret == runnable.Call()"
            );
            for i in 0..expected_size {
                check_eq!(
                    *(bytes as *mut i8).offset(i as isize) as i32,
                    *(&raw mut (*output).0 as *mut i8).offset(i as isize) as i32,
                    c"static_cast<int>(bytes[i]) == static_cast<int>(output[i])"
                );
            }
        }
    }
}

pub static MIXED_PARAM_TEST_TYPES: rt::Global<[MachineType; 19]> = rt::Global::new([
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
]);

pub unsafe fn test_stack_slot<T: Copy>(isolate: *mut Isolate, slot_type: MachineType, expected: T)
where
    BufferedRawMachineAssemblerTester<T>: rt::Destroy + Construct_3 + Return + Call_2<T, T>,
    T: CmpEqImpl<T>,
{
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::default()) < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0),
        RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 1),
    ];
    let mut rarray_gp: [i32; 1] =
        [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0),
        RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 1),
    ];
    let mut rarray_fp: [i32; 1] =
        [RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0)];
    rt::object!(palloc = Allocator::construct(&raw mut parray_gp as *mut i32, 2, &raw mut parray_fp as *mut i32, 2));
    rt::object!(ralloc = Allocator::construct(&raw mut rarray_gp as *mut i32, 1, &raw mut rarray_fp as *mut i32, 1));
    let mut config = RegisterConfig::new(palloc, ralloc);
    rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"TestStackSlot".as_ptr()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut builder = SignatureBuilderMachineSignature::new(zone, 1, 12);
    SignatureBuilderMachineSignature::add_return(&raw mut builder, MachineType::Int32());
    for _ in 0..10i32 {
        SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Int32());
    }
    SignatureBuilderMachineSignature::add_param(&raw mut builder, slot_type);
    SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
    let sig = SignatureBuilderMachineSignature::get(&raw const builder);
    let desc = RegisterConfig::create(&raw mut config, zone, sig);
    // Create inner function g. g has lots of parameters so that they are passed
    // over the stack.
    rt::local!(graph = TFGraph::construct(zone));
    rt::local!(
        g = RawMachineAssembler::construct(
            isolate,
            graph,
            desc,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support()
        )
    );
    RawMachineAssembler::store(
        g,
        slot_type.representation(),
        RawMachineAssembler::parameter(g, 11),
        RawMachineAssembler::parameter(g, 10),
        WriteBarrierKind::NoWriteBarrier,
    );
    RawMachineAssembler::return_(g, RawMachineAssembler::parameter(g, 9));
    let inner = compile_graph(isolate, c"Compute".as_ptr(), desc, graph, RawMachineAssembler::export_for_test(g));
    // Create function f with a stack slot which calls the inner function g.
    rt::object!(
        BufferedRawMachineAssemblerTester<T>,
        f = <BufferedRawMachineAssemblerTester<T> as Construct_3>::construct(isolate, zone, slot_type)
    );
    let target = RawMachineAssembler::heap_constant(
        &raw mut (*f).base.base_raw_machine_assembler,
        Handle::<HeapObject>::from_handle::<Code>(inner),
    );
    let stack_slot =
        RawMachineAssembler::stack_slot(&raw mut (*f).base.base_raw_machine_assembler, slot_type.representation(), 0);
    rt::local!(nodes, [*mut Node; 14]);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v as isize) = target;
    for i in 0..10i32 {
        *(nodes as *mut *mut Node).offset({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        } as isize) = RawMachineAssembler::int32_constant(&raw mut (*f).base.base_raw_machine_assembler, i);
    }
    let v_2 = input_count;
    input_count = v_2.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_2 as isize) = BufferedRawMachineAssemblerTester::<T>::parameter(f, 0);
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *(nodes as *mut *mut Node).offset(v_3 as isize) = stack_slot;
    RawMachineAssembler::call_n(
        &raw mut (*f).base.base_raw_machine_assembler,
        desc,
        input_count,
        nodes as *const *mut Node,
    );
    <BufferedRawMachineAssemblerTester<T> as Return>::return_(
        f,
        RawMachineAssembler::load_with_index(
            &raw mut (*f).base.base_raw_machine_assembler,
            slot_type,
            stack_slot,
            RawMachineAssembler::int_ptr_constant(&raw mut (*f).base.base_raw_machine_assembler, 0),
        ),
    );
    let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(
        expected,
        <BufferedRawMachineAssemblerTester<T> as Call_2<T, T>>::call(f, expected),
    );
    rt::check!(_cmp, v8_fatal, c"expected == f.Call(expected)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 0 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 0)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                955,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs0TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs0TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 1 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 1)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                956,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                956,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs1TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs1TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 2 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 2)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 2);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                957,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs2TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs2TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 3 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 3)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 3);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                958,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                958,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs3TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs3TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 4 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 4)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 4);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_4_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                959,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                959,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS4_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs4TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs4TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 5 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 5)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_5_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                960,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                960,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS5_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs5TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs5TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 6 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 6)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 6);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_6_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                961,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS6_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs6TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs6TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 7 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 7)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 7);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_7_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                962,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                962,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS7_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs7TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs7TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 8 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 8)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 8);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_8_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                963,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                963,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs8TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs8TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 9 < NUM_REGISTERS && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 9)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 9);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_9_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_9_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs9Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                964,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                964,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs9Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_9_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS9_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs9TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs9TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 10 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 10)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_10_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_10_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                965,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_10_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS10_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs10TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS10_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs10TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 11 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 11)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 11);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_11_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_11_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_11_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs11Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                966,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                966,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs11Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_11_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS11_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs11TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS11_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs11TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs11TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 12 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 12)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 12);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_12_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_12_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_12_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs12Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_12".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                967,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                967,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs12Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_12_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS12_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs12TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS12_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs12TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs12TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 13 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 13)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 13);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_13_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_13_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_13_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs13Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_13".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                968,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                968,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs13Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_13_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS13_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs13TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS13_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs13TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs13TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 14 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 14)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 14);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_14_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_14_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_14_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs14Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_14".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                969,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                969,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs14Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_14_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS14_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs14TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS14_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs14TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs14TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 15 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 15)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_15_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_15_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_15_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs15Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                970,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                970,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs15Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_15_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS15_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs15TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS15_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs15TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs15TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 16 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 16)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 16);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_16_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_16_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                971,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                971,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS16_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs16TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS16_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs16TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 17 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 17)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 17);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_17_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_17_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_17_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs17Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_17".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                972,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs17Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_17_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS17_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs17TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS17_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs17TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs17TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 18 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 18)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 18);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_18_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_18_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_18_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs18Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_18".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                973,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                973,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs18Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_18_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS18_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs18TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS18_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs18TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs18TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test {
    pub unsafe fn test_body(this: *mut Self) {
        if 19 < NUM_REGISTERS
            && RegisterConfiguration::is_allocatable_general_code(RegisterConfiguration::default(), 19)
        {
            test_run_int32_sub_with_ret(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 19);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_19_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_19_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_19_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs19Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_pairs_19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                974,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                974,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs19Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_19_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS19_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs19TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS19_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatablePairs19TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs19TestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatableSingleTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32SubAllAllocatableSingleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut sig = Int32Signature::new(2);
        let mut pairs = RegisterPairs::new();
        while Pairs::more(&raw mut pairs.base) {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let mut parray = rt::room!([i32; 1]);
            let mut rarray = rt::room!([i32; 1]);
            Pairs::next(&raw mut pairs.base, &raw mut rarray[0], &raw mut parray[0], true);
            rt::object!(params = Allocator::construct(&raw mut parray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
            rt::object!(rets = Allocator::construct(&raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
            let mut config = RegisterConfig::new(params, rets);
            test_int32_sub(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>));
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_single_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatableSingleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32Sub_all_allocatable_single".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                976,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                976,
            ),
            UniquePtrRunNativeCallsTestRunInt32SubAllAllocatableSingleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32SubAllAllocatableSingleTest>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32SubAllAllocatableSingleTest>::new_run_native_calls_test_run_int32_sub_all_allocatable_single_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatableSingleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatableSingleTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatableSingleTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatableSingleTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatableSingleTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatableSingleTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatableSingleTest),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestRunInt32SubAllAllocatableSingleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32SubAllAllocatableSingleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatableSingleTestVtable {
        destroy: RunNativeCallsTestRunInt32SubAllAllocatableSingleTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32SubAllAllocatableSingleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32SubAllAllocatableSingleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut sig = Int32Signature::new(20);
        let mut pairs = RegisterPairs::new();
        while Pairs::more(&raw mut pairs.base) {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let mut parray = rt::room!([i32; 2]);
            let mut rarray: [i32; 1] =
                [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
            Pairs::next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::object!(params = Allocator::construct(&raw mut parray as *mut i32, 2, std::ptr::null_mut::<i32>(), 0));
            rt::object!(rets = Allocator::construct(&raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
            let mut config = RegisterConfig::new(params, rets);
            copy_twenty_int32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>));
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_copy_twenty_int32_all_allocatable_pairs_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_CopyTwentyInt32_all_allocatable_pairs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                992,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                992,
            ),
            UniquePtrRunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest>>(TestFactoryImplVtable::<RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest>::new_run_native_calls_test_run_copy_twenty_int32_all_allocatable_pairs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest),
    pub setup: unsafe fn(
        *mut RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTestVtable {
        destroy: RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum1Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1015,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1015,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum1Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum1Test>::new_run_native_calls_test_run_int32_weighted_sum_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum1TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum1Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum1Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum1Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum1Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum1Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum1TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum1Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum2Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 2);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1016,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1016,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum2Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum2Test>::new_run_native_calls_test_run_int32_weighted_sum_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum2TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum2Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum2Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum2Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum2Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum2Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum2TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum2Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum3Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum3Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 3);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1017,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1017,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum3Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum3Test>::new_run_native_calls_test_run_int32_weighted_sum_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum3TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum3Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum3Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum3Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum3Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum3Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum3TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum3Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum4Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum4Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 4);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_4_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1018,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1018,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum4Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum4Test>::new_run_native_calls_test_run_int32_weighted_sum_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum4TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum4Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum4Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum4Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum4Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum4Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum4TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum4Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum5Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum5Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_5_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1019,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1019,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum5Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum5Test>::new_run_native_calls_test_run_int32_weighted_sum_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum5TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum5Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum5Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum5Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum5Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum5Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum5TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum5Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum7Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum7Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 7);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_7_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1020,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1020,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum7Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum7Test>::new_run_native_calls_test_run_int32_weighted_sum_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum7TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum7Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum7Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum7Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum7Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum7Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum7TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum7Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum9Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum9Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 9);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_9_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_9_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum9Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1021,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1021,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum9Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum9Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum9Test>::new_run_native_calls_test_run_int32_weighted_sum_9_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM9_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum9TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum9Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum9Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum9Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum9Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum9Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum9Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum9TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum9Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum11Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum11Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 11);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_11_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_11_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_11_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum11Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1022,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1022,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum11Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum11Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum11Test>::new_run_native_calls_test_run_int32_weighted_sum_11_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum11Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM11_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum11TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum11Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum11Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum11Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum11Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum11Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum11Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM11_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum11TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum11TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum11Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum11Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum11Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum17Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum17Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 17);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_17_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_17_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_17_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum17Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_17".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1023,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1023,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum17Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum17Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum17Test>::new_run_native_calls_test_run_int32_weighted_sum_17_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum17Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM17_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum17TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum17Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum17Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum17Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum17Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum17Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum17Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM17_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum17TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum17TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum17Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum17Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum17Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum19Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32WeightedSum19Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_weighted_sum_of_size(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 19);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_19_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_19_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_19_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32WeightedSum19Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_WeightedSum_19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1024,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1024,
            ),
            UniquePtrRunNativeCallsTestRunInt32WeightedSum19Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32WeightedSum19Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32WeightedSum19Test>::new_run_native_calls_test_run_int32_weighted_sum_19_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32WeightedSum19Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM19_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum19TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum19Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum19Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum19Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum19Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum19Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32WeightedSum19Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM19_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32WeightedSum19TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum19TestVtable {
        destroy: RunNativeCallsTestRunInt32WeightedSum19Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32WeightedSum19Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32WeightedSum19Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select0Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select0Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<0>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_0_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1032,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1032,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select0Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select0Test>::new_run_native_calls_test_run_int32_select_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select0TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select0Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select0Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select0Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select0Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select0Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select0TestVtable {
        destroy: RunNativeCallsTestRunInt32Select0Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select1Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<1>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1033,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select1Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select1Test>::new_run_native_calls_test_run_int32_select_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select1TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select1Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select1Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select1Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select1Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select1Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select1TestVtable {
        destroy: RunNativeCallsTestRunInt32Select1Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select2Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<2>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1034,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1034,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select2Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select2Test>::new_run_native_calls_test_run_int32_select_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select2TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select2Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select2Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select2Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select2Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select2Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select2TestVtable {
        destroy: RunNativeCallsTestRunInt32Select2Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select3Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select3Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<3>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1035,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1035,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select3Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select3Test>::new_run_native_calls_test_run_int32_select_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select3TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select3Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select3Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select3Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select3Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select3Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select3TestVtable {
        destroy: RunNativeCallsTestRunInt32Select3Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select4Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select4Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<4>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_4_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1036,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1036,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select4Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select4Test>::new_run_native_calls_test_run_int32_select_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select4TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select4Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select4Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select4Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select4Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select4Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select4TestVtable {
        destroy: RunNativeCallsTestRunInt32Select4Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select5Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select5Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<5>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_5_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1037,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1037,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select5Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select5Test>::new_run_native_calls_test_run_int32_select_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select5TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select5Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select5Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select5Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select5Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select5Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select5TestVtable {
        destroy: RunNativeCallsTestRunInt32Select5Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select6Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select6Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<6>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_6_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_6_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1038,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1038,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select6Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select6Test>::new_run_native_calls_test_run_int32_select_6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select6TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select6Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select6Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select6Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select6Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select6Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select6TestVtable {
        destroy: RunNativeCallsTestRunInt32Select6Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select11Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select11Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<11>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_11_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_11_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_11_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select11Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_11".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1039,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1039,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select11Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select11Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select11Test>::new_run_native_calls_test_run_int32_select_11_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select11Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT11_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select11TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select11Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select11Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select11Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select11Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select11Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select11Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT11_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select11TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select11TestVtable {
        destroy: RunNativeCallsTestRunInt32Select11Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select11Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select11Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select15Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select15Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<15>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_15_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_15_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_15_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select15Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1040,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1040,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select15Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select15Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select15Test>::new_run_native_calls_test_run_int32_select_15_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select15Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT15_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select15TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select15Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select15Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select15Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select15Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select15Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select15Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT15_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select15TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select15TestVtable {
        destroy: RunNativeCallsTestRunInt32Select15Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select15Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select15Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select19Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select19Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<19>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_19_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_19_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_19_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select19Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_19".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1041,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select19Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select19Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select19Test>::new_run_native_calls_test_run_int32_select_19_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select19Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT19_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select19TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select19Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select19Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select19Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select19Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select19Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select19Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT19_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select19TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select19TestVtable {
        destroy: RunNativeCallsTestRunInt32Select19Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select19Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select19Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select45Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select45Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<45>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_45_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_45_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_45_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select45Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_45".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1042,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1042,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select45Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select45Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select45Test>::new_run_native_calls_test_run_int32_select_45_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select45Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT45_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select45TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select45Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select45Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select45Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select45Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select45Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select45Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT45_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select45TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select45TestVtable {
        destroy: RunNativeCallsTestRunInt32Select45Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select45Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select45Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select62Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select62Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<62>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_62_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_62_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_62_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select62Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_62".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1043,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1043,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select62Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select62Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select62Test>::new_run_native_calls_test_run_int32_select_62_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select62Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT62_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select62TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select62Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select62Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select62Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select62Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select62Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select62Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT62_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select62TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select62TestVtable {
        destroy: RunNativeCallsTestRunInt32Select62Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select62Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select62Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select63Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunInt32Select63Test {
    pub unsafe fn test_body(this: *mut Self) {
        test_int32_select::<63>(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_63_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_63_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_63_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunInt32Select63Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_Int32_Select_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1044,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1044,
            ),
            UniquePtrRunNativeCallsTestRunInt32Select63Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunInt32Select63Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunInt32Select63Test>::new_run_native_calls_test_run_int32_select_63_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunInt32Select63Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT63_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select63TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunInt32Select63Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunInt32Select63Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunInt32Select63Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunInt32Select63Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunInt32Select63Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunInt32Select63Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT63_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunInt32Select63TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunInt32Select63TestVtable {
        destroy: RunNativeCallsTestRunInt32Select63Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunInt32Select63Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunInt32Select63Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestInt64SelectRegistersTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestInt64SelectRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        if RegisterConfiguration::num_allocatable_general_registers(RegisterConfiguration::default()) < 2 {
            return;
        }
        // TODO(titzer): int64 on 32-bit platforms
        if SYSTEM_POINTER_SIZE < 8 {
            return;
        }
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::get_allocatable_general_code(RegisterConfiguration::default(), 0)];
        let mut sig = ArgsBufferSig::<isize>::new(2);
        let mut pairs = RegisterPairs::new();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        while Pairs::more(&raw mut pairs.base) {
            let mut parray = rt::room!([i32; 2]);
            Pairs::next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::object!(params = Allocator::construct(&raw mut parray as *mut i32, 2, std::ptr::null_mut::<i32>(), 0));
            rt::object!(rets = Allocator::construct(&raw mut rarray as *mut i32, 1, std::ptr::null_mut::<i32>(), 0));
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            run_select_0_isize(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_1_isize(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_int64_select_registers_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestInt64SelectRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int64Select_registers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1046,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1046,
            ),
            UniquePtrRunNativeCallsTestInt64SelectRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestInt64SelectRegistersTest>>(TestFactoryImplVtable::<RunNativeCallsTestInt64SelectRegistersTest>::new_run_native_calls_test_int64_select_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestInt64SelectRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestInt64SelectRegistersTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestInt64SelectRegistersTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestInt64SelectRegistersTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestInt64SelectRegistersTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestInt64SelectRegistersTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestInt64SelectRegistersTest),
    pub setup: unsafe fn(*mut RunNativeCallsTestInt64SelectRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestInt64SelectRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestInt64SelectRegistersTestVtable {
        destroy: RunNativeCallsTestInt64SelectRegistersTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestInt64SelectRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestInt64SelectRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat32SelectRegistersTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestFloat32SelectRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::default()) < 2 {
            return;
        }
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::get_allocatable_float_code(RegisterConfiguration::default(), 0)];
        let mut sig = ArgsBufferSig::<f32>::new(2);
        // Although we want to create 32-bit float register parameters for this test,
        // wasm::LinkageAllocator (used by RegisterConfig below) expects an array of
        // double registers. On arm, it uses this array to allocate a D register
        // first, and remaps it to an (even-numbered) S register if a Float32 was
        // requested (see wasm::LinkageAllocator::next_fp_reg).
        let mut pairs = Float64RegisterPairs::new();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        while Pairs::more(&raw mut pairs.base) {
            let mut parray = rt::room!([i32; 2]);
            Pairs::next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::object!(params = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut parray as *mut i32, 2));
            rt::object!(rets = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1));
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            run_select_0_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_1_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float32_select_registers_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestFloat32SelectRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float32Select_registers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1072,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1072,
            ),
            UniquePtrRunNativeCallsTestFloat32SelectRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestFloat32SelectRegistersTest>>(TestFactoryImplVtable::<RunNativeCallsTestFloat32SelectRegistersTest>::new_run_native_calls_test_float32_select_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestFloat32SelectRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat32SelectRegistersTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestFloat32SelectRegistersTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestFloat32SelectRegistersTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestFloat32SelectRegistersTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestFloat32SelectRegistersTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestFloat32SelectRegistersTest),
    pub setup: unsafe fn(*mut RunNativeCallsTestFloat32SelectRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestFloat32SelectRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestFloat32SelectRegistersTestVtable {
        destroy: RunNativeCallsTestFloat32SelectRegistersTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestFloat32SelectRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestFloat32SelectRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64SelectRegistersTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestFloat64SelectRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        if RegisterConfiguration::num_allocatable_double_registers(RegisterConfiguration::default()) < 2 {
            return;
        }
        if RegisterConfiguration::num_allocatable_general_registers(RegisterConfiguration::default()) < 2 {
            return;
        }
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0)];
        let mut sig = ArgsBufferSig::<f64>::new(2);
        let mut pairs = Float64RegisterPairs::new();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        while Pairs::more(&raw mut pairs.base) {
            let mut parray = rt::room!([i32; 2]);
            Pairs::next(&raw mut pairs.base, &raw mut parray[0], &raw mut parray[1], false);
            rt::object!(params = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut parray as *mut i32, 2));
            rt::object!(rets = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1));
            let mut config = RegisterConfig::new(params, rets);
            let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            run_select_0_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_1_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float64_select_registers_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestFloat64SelectRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float64Select_registers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1102,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1102,
            ),
            UniquePtrRunNativeCallsTestFloat64SelectRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestFloat64SelectRegistersTest>>(TestFactoryImplVtable::<RunNativeCallsTestFloat64SelectRegistersTest>::new_run_native_calls_test_float64_select_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestFloat64SelectRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64SelectRegistersTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestFloat64SelectRegistersTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestFloat64SelectRegistersTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestFloat64SelectRegistersTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestFloat64SelectRegistersTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestFloat64SelectRegistersTest),
    pub setup: unsafe fn(*mut RunNativeCallsTestFloat64SelectRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestFloat64SelectRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestFloat64SelectRegistersTestVtable {
        destroy: RunNativeCallsTestFloat64SelectRegistersTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestFloat64SelectRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestFloat64SelectRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat32SelectStackParamsReturnRegTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestFloat32SelectStackParamsReturnRegTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::get_allocatable_float_code(RegisterConfiguration::default(), 0)];
        rt::object!(params = Allocator::construct(std::ptr::null_mut::<i32>(), 0, std::ptr::null_mut::<i32>(), 0));
        rt::object!(rets = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1));
        let mut config = RegisterConfig::new(params, rets);
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        for count in 1..6i32 {
            let mut sig = ArgsBufferSig::<f32>::new(count);
            let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            run_select_0_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_1_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_2_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_3_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_4_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_5_f32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float32_select_stack_params_return_reg_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestFloat32SelectStackParamsReturnRegTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float32Select_stack_params_return_reg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1127,
            ),
            UniquePtrRunNativeCallsTestFloat32SelectStackParamsReturnRegTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestFloat32SelectStackParamsReturnRegTest>>(TestFactoryImplVtable::<RunNativeCallsTestFloat32SelectStackParamsReturnRegTest>::new_run_native_calls_test_float32_select_stack_params_return_reg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestFloat32SelectStackParamsReturnRegTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat32SelectStackParamsReturnRegTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestFloat32SelectStackParamsReturnRegTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestFloat32SelectStackParamsReturnRegTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestFloat32SelectStackParamsReturnRegTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestFloat32SelectStackParamsReturnRegTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestFloat32SelectStackParamsReturnRegTest),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestFloat32SelectStackParamsReturnRegTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestFloat32SelectStackParamsReturnRegTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestFloat32SelectStackParamsReturnRegTestVtable {
        destroy: RunNativeCallsTestFloat32SelectStackParamsReturnRegTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestFloat32SelectStackParamsReturnRegTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestFloat32SelectStackParamsReturnRegTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64SelectStackParamsReturnRegTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestFloat64SelectStackParamsReturnRegTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0)];
        rt::object!(params = Allocator::construct(std::ptr::null_mut::<i32>(), 0, std::ptr::null_mut::<i32>(), 0));
        rt::object!(rets = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1));
        let mut config = RegisterConfig::new(params, rets);
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        for count in 1..6i32 {
            let mut sig = ArgsBufferSig::<f64>::new(count);
            let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
            run_select_0_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_1_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_2_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_3_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_4_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
            run_select_5_f64(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float64_select_stack_params_return_reg_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestFloat64SelectStackParamsReturnRegTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float64Select_stack_params_return_reg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1147,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1147,
            ),
            UniquePtrRunNativeCallsTestFloat64SelectStackParamsReturnRegTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestFloat64SelectStackParamsReturnRegTest>>(TestFactoryImplVtable::<RunNativeCallsTestFloat64SelectStackParamsReturnRegTest>::new_run_native_calls_test_float64_select_stack_params_return_reg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestFloat64SelectStackParamsReturnRegTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64SelectStackParamsReturnRegTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestFloat64SelectStackParamsReturnRegTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestFloat64SelectStackParamsReturnRegTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestFloat64SelectStackParamsReturnRegTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestFloat64SelectStackParamsReturnRegTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestFloat64SelectStackParamsReturnRegTest),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestFloat64SelectStackParamsReturnRegTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestFloat64SelectStackParamsReturnRegTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestFloat64SelectStackParamsReturnRegTestVtable {
        destroy: RunNativeCallsTestFloat64SelectStackParamsReturnRegTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestFloat64SelectStackParamsReturnRegTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestFloat64SelectStackParamsReturnRegTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64StackParamsToStackParamsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestFloat64StackParamsToStackParamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut rarray: [i32; 1] =
            [RegisterConfiguration::get_allocatable_double_code(RegisterConfiguration::default(), 0)];
        rt::object!(params = Allocator::construct(std::ptr::null_mut::<i32>(), 0, std::ptr::null_mut::<i32>(), 0));
        rt::object!(rets = Allocator::construct(std::ptr::null_mut::<i32>(), 0, &raw mut rarray as *mut i32, 1));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        let mut sig = ArgsBufferSig::<f64>::new(2);
        let mut config = RegisterConfig::new(params, rets);
        let desc = RegisterConfig::create(&raw mut config, zone, &raw mut sig as *mut Signature<MachineType>);
        run_computation::<f64>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc, Some(build_select_with_call_0), Some(compute_select_0_f64), 1098);
        run_computation::<f64>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc, Some(build_select_with_call_1), Some(compute_select_1_f64), 1099);
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float64_stack_params_to_stack_params_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestFloat64StackParamsToStackParamsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Float64StackParamsToStackParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1168,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1168,
            ),
            UniquePtrRunNativeCallsTestFloat64StackParamsToStackParamsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestFloat64StackParamsToStackParamsTest>>(TestFactoryImplVtable::<RunNativeCallsTestFloat64StackParamsToStackParamsTest>::new_run_native_calls_test_float64_stack_params_to_stack_params_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestFloat64StackParamsToStackParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64StackParamsToStackParamsTestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestFloat64StackParamsToStackParamsTest),
    pub delete: unsafe fn(*mut RunNativeCallsTestFloat64StackParamsToStackParamsTest),
    pub set_up: unsafe fn(*mut RunNativeCallsTestFloat64StackParamsToStackParamsTest),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestFloat64StackParamsToStackParamsTest),
    pub test_body: unsafe fn(*mut RunNativeCallsTestFloat64StackParamsToStackParamsTest),
    pub setup:
        unsafe fn(*mut RunNativeCallsTestFloat64StackParamsToStackParamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestFloat64StackParamsToStackParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestFloat64StackParamsToStackParamsTestVtable {
        destroy: RunNativeCallsTestFloat64StackParamsToStackParamsTest::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestFloat64StackParamsToStackParamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestFloat64StackParamsToStackParamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams0Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestMixedParams0Test {
    pub unsafe fn test_body(this: *mut Self) {
        mixed_param_test(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
    }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_0_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestMixedParams0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MixedParams_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1189,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1189,
            ),
            UniquePtrRunNativeCallsTestMixedParams0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestMixedParams0Test>>(TestFactoryImplVtable::<RunNativeCallsTestMixedParams0Test>::new_run_native_calls_test_mixed_params_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestMixedParams0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_MIXED_PARAMS0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams0TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestMixedParams0Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestMixedParams0Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestMixedParams0Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestMixedParams0Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestMixedParams0Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestMixedParams0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestMixedParams0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestMixedParams0TestVtable {
        destroy: RunNativeCallsTestMixedParams0Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestMixedParams0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestMixedParams0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestMixedParams1Test {
    pub unsafe fn test_body(this: *mut Self) {
        mixed_param_test(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1);
    }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestMixedParams1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MixedParams_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1190,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1190,
            ),
            UniquePtrRunNativeCallsTestMixedParams1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestMixedParams1Test>>(TestFactoryImplVtable::<RunNativeCallsTestMixedParams1Test>::new_run_native_calls_test_mixed_params_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestMixedParams1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_MIXED_PARAMS1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams1TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestMixedParams1Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestMixedParams1Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestMixedParams1Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestMixedParams1Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestMixedParams1Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestMixedParams1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestMixedParams1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestMixedParams1TestVtable {
        destroy: RunNativeCallsTestMixedParams1Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestMixedParams1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestMixedParams1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestMixedParams2Test {
    pub unsafe fn test_body(this: *mut Self) {
        mixed_param_test(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 2);
    }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestMixedParams2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MixedParams_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1191,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1191,
            ),
            UniquePtrRunNativeCallsTestMixedParams2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestMixedParams2Test>>(TestFactoryImplVtable::<RunNativeCallsTestMixedParams2Test>::new_run_native_calls_test_mixed_params_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestMixedParams2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_MIXED_PARAMS2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams2TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestMixedParams2Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestMixedParams2Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestMixedParams2Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestMixedParams2Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestMixedParams2Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestMixedParams2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestMixedParams2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestMixedParams2TestVtable {
        destroy: RunNativeCallsTestMixedParams2Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestMixedParams2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestMixedParams2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams3Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestMixedParams3Test {
    pub unsafe fn test_body(this: *mut Self) {
        mixed_param_test(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 3);
    }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestMixedParams3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MixedParams_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1192,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1192,
            ),
            UniquePtrRunNativeCallsTestMixedParams3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestMixedParams3Test>>(TestFactoryImplVtable::<RunNativeCallsTestMixedParams3Test>::new_run_native_calls_test_mixed_params_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestMixedParams3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_MIXED_PARAMS3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams3TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestMixedParams3Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestMixedParams3Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestMixedParams3Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestMixedParams3Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestMixedParams3Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestMixedParams3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestMixedParams3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestMixedParams3TestVtable {
        destroy: RunNativeCallsTestMixedParams3Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestMixedParams3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestMixedParams3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotInt32Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunStackSlotInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let magic: i32 = 0x12345678;
        test_stack_slot::<i32>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), MachineType::Int32(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_int32_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunStackSlotInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunStackSlotInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1194,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1194,
            ),
            UniquePtrRunNativeCallsTestRunStackSlotInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunStackSlotInt32Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunStackSlotInt32Test>::new_run_native_calls_test_run_stack_slot_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunStackSlotInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotInt32TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt32Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt32Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt32Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt32Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt32Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunStackSlotInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunStackSlotInt32TestVtable {
        destroy: RunNativeCallsTestRunStackSlotInt32Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunStackSlotInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunStackSlotInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotInt64Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunStackSlotInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let magic: isize = 0x123456789ABCDEF0;
        test_stack_slot::<isize>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), MachineType::Int64(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_int64_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunStackSlotInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunStackSlotInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1200,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1200,
            ),
            UniquePtrRunNativeCallsTestRunStackSlotInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunStackSlotInt64Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunStackSlotInt64Test>::new_run_native_calls_test_run_stack_slot_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunStackSlotInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotInt64TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt64Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt64Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt64Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt64Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt64Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunStackSlotInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunStackSlotInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunStackSlotInt64TestVtable {
        destroy: RunNativeCallsTestRunStackSlotInt64Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunStackSlotInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunStackSlotInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotFloat32Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunStackSlotFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let magic: f32 = 1234.125;
        test_stack_slot::<f32>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), MachineType::Float32(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_float32_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunStackSlotFloat32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunStackSlotFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1206,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1206,
            ),
            UniquePtrRunNativeCallsTestRunStackSlotFloat32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunStackSlotFloat32Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunStackSlotFloat32Test>::new_run_native_calls_test_run_stack_slot_float32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunStackSlotFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotFloat32TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat32Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat32Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat32Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat32Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat32Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunStackSlotFloat32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunStackSlotFloat32TestVtable {
        destroy: RunNativeCallsTestRunStackSlotFloat32Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunStackSlotFloat32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunStackSlotFloat32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotFloat64Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunNativeCallsTestRunStackSlotFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let magic: f64 = 3456.375;
        test_stack_slot::<f64>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), MachineType::Float64(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_float64_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunNativeCallsTestRunStackSlotFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunNativeCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunStackSlotFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1211,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-native-calls-unittest.cc".as_ptr(),
                1211,
            ),
            UniquePtrRunNativeCallsTestRunStackSlotFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunNativeCallsTestRunStackSlotFloat64Test>>(TestFactoryImplVtable::<RunNativeCallsTestRunStackSlotFloat64Test>::new_run_native_calls_test_run_stack_slot_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunNativeCallsTestRunStackSlotFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotFloat64TestVtable {
    pub destroy: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat64Test),
    pub delete: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat64Test),
    pub set_up: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat64Test),
    pub tear_down: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat64Test),
    pub test_body: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat64Test),
    pub setup: unsafe fn(*mut RunNativeCallsTestRunStackSlotFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunNativeCallsTestRunStackSlotFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunNativeCallsTestRunStackSlotFloat64TestVtable {
        destroy: RunNativeCallsTestRunStackSlotFloat64Test::destroy,
        delete: |p0| unsafe {
            RunNativeCallsTestRunStackSlotFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunNativeCallsTestRunStackSlotFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
