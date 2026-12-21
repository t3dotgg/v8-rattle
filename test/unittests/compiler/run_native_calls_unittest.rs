// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-native-calls-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::builtin_definitions::builtin;
use crate::lib::memory::{
    UniquePtrRunNativeCallsTestFloat32SelectRegistersTest,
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
    default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_le, check_not_null, v8_fatal};
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineSemantic, MachineType, element_size_log2_of, is_floating_point,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{LocationSignature, MachineSignature, SignatureBuilder};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    DOUBLE_SIZE, INVALID_WASM_SIGNATURE_HASH, SYSTEM_POINTER_SIZE, js_parameter_count, kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::overflowing_math::add_with_wraparound_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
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
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::BufferedRawMachineAssemblerTester;
use crate::test_::unittests::compiler::graph_and_builders::GraphAndBuilders;
use crate::test_::unittests::copies::test_::common::c_signature::CSignatureOf;
use crate::test_::unittests::copies::test_::common::call_tester::CodeRunner;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Picks a representative pair of integers from the given range.
/// If there are less than {max_pairs} possible pairs, do them all, otherwise try
/// to select a representative set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pairs {
    pub range: i32,
    pub codes: Ptr<i32>,
    pub max_pairs: i32,
    pub counter: i32,
}

impl Pairs {
    #[inline]
    pub unsafe fn new(max_pairs: i32, range: i32, codes: Ptr<i32>) -> Self {
        let mut this = Self { range, codes, max_pairs: 0, counter: 0 };
        this.max_pairs = max_pairs.min(this.range.wrapping_mul(this.range));
        this.counter = 0;
        this
    }

    #[inline]
    pub unsafe fn more(&self) -> bool { self.counter < self.max_pairs }

    #[inline]
    pub unsafe fn next(&self, r0: Ptr<i32>, r1: Ptr<i32>, same_is_ok: bool) {
        loop {
            // Find the next pair.
            if self.exhaustive() {
                *r0.m() = *self.codes.offset(rt::rem(self.counter, self.range) as isize);
                *r1.m() = *self.codes.offset(rt::div(self.counter, self.range) as isize);
            } else {
                // Try each integer at least once for both r0 and r1.
                let index = self.counter / 2;
                if (self.counter & 1) != 0 {
                    *r0.m() = *self.codes.offset(rt::rem(index, self.range) as isize);
                    *r1.m() = *self.codes.offset(rt::div(index, self.range) as isize);
                } else {
                    *r1.m() = *self.codes.offset(rt::rem(index, self.range) as isize);
                    *r0.m() = *self.codes.offset(rt::div(index, self.range) as isize);
                }
            }
            self.m().counter = self.counter.wrapping_add(1);
            if same_is_ok || *r0 != *r1 {
                break;
            }
            if self.counter == self.max_pairs {
                // For the last hurrah, reg#0 with reg#n-1
                *r0.m() = *self.codes.add(0);
                *r1.m() = *self.codes.offset(self.range.wrapping_sub(1) as isize);
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn exhaustive(&self) -> bool { self.max_pairs == self.range.wrapping_mul(self.range) }
}

/// Pairs of general purpose registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterPairs {
    pub base: Pairs,
}

rt::derives!(RegisterPairs, base: Pairs);

impl RegisterPairs {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Pairs::new(
                100,
                RegisterConfiguration::default().num_allocatable_general_registers(),
                RegisterConfiguration::default().allocatable_general_codes(),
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

rt::derives!(Float64RegisterPairs, base: Pairs);

impl Float64RegisterPairs {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Pairs::new(
                100,
                RegisterConfiguration::default().num_allocatable_double_registers(),
                RegisterConfiguration::default().allocatable_double_codes(),
            ),
        }
    }
}

/// Helper for allocating either an GP or FP reg, or the next stack slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocator {
    pub gp: vector<Register, allocator<Register>>,
    pub fp: vector<XMMRegister, allocator<XMMRegister>>,
    pub reg_allocator: unique_ptr<LinkageAllocator, default_delete<LinkageAllocator>>,
    pub stack_offset: i32,
}

impl Allocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.reg_allocator.destroy_2();
        self.fp.destroy();
        self.gp.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, gp: Ptr<i32>, gpc: i32, fp: Ptr<i32>, fpc: i32) {
        self.m().gp = vector::<Register, allocator<Register>>::new();
        self.m().fp = vector::<XMMRegister, allocator<XMMRegister>>::new();
        self.m().reg_allocator = unique_ptr::<LinkageAllocator, default_delete<LinkageAllocator>>::new();
        self.m().stack_offset = 0;
        for i in 0..gpc {
            self.gp.push_back_move(RegisterBase::<Register>::from_code(*gp.offset(i as isize) as i8));
        }
        for i in 0..fpc {
            self.fp.push_back_move(RegisterBase::<XMMRegister>::from_code(*fp.offset(i as isize) as i8));
        }
        self.reset();
    }

    #[inline]
    pub unsafe fn stack_offset(&self) -> i32 { self.stack_offset }

    #[inline]
    pub unsafe fn next(&self, type_: MachineType) -> LinkageLocation {
        if is_floating_point(type_.representation()) {
            // Allocate a floating point register/stack location.
            if self.reg_allocator.can_allocate_fp(type_.representation()) {
                let code = self.reg_allocator.next_fp_reg(type_.representation());
                LinkageLocation::for_register(code, type_)
            } else {
                let offset: i32 = -1 - self.stack_offset;
                self.m().stack_offset = self.stack_offset.wrapping_add(self.stack_words(type_));
                LinkageLocation::for_caller_frame_slot(offset, type_)
            }
        } else {
            // Allocate a general purpose register/stack location.
            if self.reg_allocator.can_allocate_gp() {
                let code = self.reg_allocator.next_gp_reg();
                LinkageLocation::for_register(code, type_)
            } else {
                let offset: i32 = -1 - self.stack_offset;
                self.m().stack_offset = self.stack_offset.wrapping_add(self.stack_words(type_));
                LinkageLocation::for_caller_frame_slot(offset, type_)
            }
        }
    }

    #[inline]
    pub unsafe fn stack_words(&self, type_: MachineType) -> i32 {
        let size: i32 = 1i32.wrapping_shl(element_size_log2_of(type_.representation()) as u32);
        if size <= SYSTEM_POINTER_SIZE { 1 } else { size / SYSTEM_POINTER_SIZE }
    }

    #[inline]
    pub unsafe fn reset(&self) {
        self.m().stack_offset = 0;
        self.reg_allocator.reset_ptr(rt::new_at(
            rt::operator_new(size_of::<LinkageAllocator>()).cast::<LinkageAllocator>(),
            LinkageAllocator::new(
                self.gp.data_mut(),
                self.gp.size() as i32,
                self.fp.data_mut(),
                self.fp.size() as i32,
                Ptr::null(),
                0,
            ),
        ));
    }
}

impl rt::Destroy for Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Allocator) { Allocator::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterConfig {
    pub params: Ptr<Allocator>,
    pub rets: Ptr<Allocator>,
}

impl RegisterConfig {
    #[inline]
    pub unsafe fn new(p: Ptr<Allocator>, r: Ptr<Allocator>) -> Self { Self { params: p, rets: r } }

    #[inline]
    pub unsafe fn create(&self, zone: Ptr<Zone>, msig: Ptr<MachineSignature>) -> Ptr<CallDescriptor> {
        self.rets.reset();
        self.params.reset();
        let locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(
            zone,
            msig.return_count(),
            msig.parameter_count(),
        );
        // Add return location(s).
        let return_count = locations.return_count as i32;
        for i in 0..return_count {
            locations.add_return_location_signature(self.rets.next(msig.get_return(i as usize)));
        }
        // Add register and/or stack parameter(s).
        let parameter_count = msig.parameter_count() as i32;
        for i in 0..parameter_count {
            locations.add_param_location_signature(self.params.next(msig.get_param(i as usize)));
        }
        let callee_save_registers = RegListBase::<Register>::new();
        let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::for_any_register(MachineType::None_());
        let stack_param_count = self.params.stack_offset();
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp regs
        zone.make_call_descriptor(
            CallDescriptorKind::CallCodeObject,
            CODE_ENTRYPOINT_TAG_FOR_TESTING,
            target_type,
            target_loc,
            locations.get(),
            stack_param_count as usize,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            callee_save_registers,
            callee_save_fp_registers,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            c"c-call".p(),
            RegListBase::new(),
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
    pub base: MachineSignature,
}

rt::derives!(Int32Signature, base: MachineSignature);

impl Int32Signature {
    #[inline]
    pub unsafe fn new(param_count: i32) -> Self {
        let this = Self { base: MachineSignature::new(1, param_count as usize, INT_TYPES.p().cast()) };
        let _cmp = MAX_PARAM_COUNT >= param_count;
        rt::check!(_cmp, v8_fatal, c"kMaxParamCount >= param_count");
        this
    }
}

pub unsafe fn compile_graph(
    isolate: Ptr<Isolate>,
    name: Ptr<i8>,
    call_descriptor: Ptr<CallDescriptor>,
    graph: Ptr<TFGraph>,
    schedule: Ptr<Schedule>,
) -> Handle_2<Code> {
    rt::object!(
        info = OptimizedCompilationInfo::construct(
            string_view::of(c"testing"),
            graph.zone(),
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId
        )
    );
    let code = Pipeline::generate_code_for_testing_with_call_descriptor(
        info,
        isolate,
        call_descriptor,
        graph,
        Ptr::to(&mut AssemblerOptions::default(isolate)),
        schedule,
    )
    .to_handle_checked();
    code
}

pub unsafe fn wrap_with_c_function(
    isolate: Ptr<Isolate>,
    inner: Handle_2<Code>,
    call_descriptor: Ptr<CallDescriptor>,
) -> DirectHandle<Code> {
    rt::object!(zone = Zone::construct(isolate.allocator(), c"WrapWithCFunction".p()));
    let param_count = call_descriptor.parameter_count() as i32;
    rt::local!(caller = GraphAndBuilders::construct(zone));
    let b = caller;
    let start = b.graph().new_node_2(b.common().start(param_count.wrapping_add(3)));
    b.graph().set_start(start);
    let target =
        b.graph().new_node_2(b.common().heap_constant(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(inner))));
    // Add arguments to the call.
    let args = zone.allocate_array::<Ptr<Node>>(param_count.wrapping_add(3) as usize);
    let mut index: i32 = 0;
    let v = index;
    index = v.wrapping_add(1);
    *args.offset(v as isize).m() = target;
    for i in 0..param_count {
        *args.offset(index as isize).m() = b.graph().new_node_with_node(b.common().parameter(i, Ptr::null()), start);
        index = index.wrapping_add(1);
    }
    let v_2 = index;
    index = v_2.wrapping_add(1);
    *args.offset(v_2 as isize).m() = start; // effect.
    let v_3 = index;
    index = v_3.wrapping_add(1);
    *args.offset(v_3 as isize).m() = start; // control.
    // Build the call and return nodes.
    let call =
        b.graph().new_node_with_input_count(b.common().call(call_descriptor), param_count.wrapping_add(3), args, false);
    let zero = b.graph().new_node_2(b.common().int32_constant(0));
    let ret_ = b.graph().new_node_with_4_nodes(b.common().return_(1), zero, call, call, start);
    b.graph().set_end(ret_);
    let msig = call_descriptor.get_machine_signature(zone);
    let cdesc = Linkage::get_simplified_c_descriptor(
        zone,
        msig,
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::InitializeRootRegister),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
    );
    DirectHandle::from_handle(compile_graph(isolate, c"wrapper".p(), cdesc, caller.graph(), Ptr::null()))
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
    pub base: MachineSignature,
    pub _of: PhantomData<CType>,
}

rt::derives!([CType: Copy] ArgsBufferSig<CType>, base: MachineSignature);

impl<CType: Copy> ArgsBufferSig<CType> {
    #[inline]
    pub unsafe fn new(param_count: i32) -> Self
    where
        ArgsBuffer<CType>: MachTypes,
    {
        let this = Self {
            base: MachineSignature::new(1, param_count as usize, <ArgsBuffer<CType> as MachTypes>::mach_types()),
            _of: PhantomData,
        };
        let _cmp = ARGS_BUFFER_MAX_PARAM_COUNT >= param_count;
        rt::check!(_cmp, v8_fatal, c"kMaxParamCount >= param_count");
        this
    }
}

pub const ARGS_BUFFER_MAX_PARAM_COUNT: i32 = 64;

impl<CType: Copy> ArgsBuffer<CType> {
    #[inline]
    pub unsafe fn construct(&self, count: i32, seed: i32)
    where
        Self: Mutate,
    {
        self.m().count = count;
        self.m().seed = seed;
        // initialize the buffer with "seed 0"
        self.m().seed = 0;
        <Self as Mutate>::mutate(self);
        self.m().seed = seed;
    }
}

impl ArgsBuffer<f64> {
    #[inline]
    pub unsafe fn mach_types() -> Ptr<MachineType> {
        let t = machine_type_for_c_f64();
        if MACH_TYPES_TYPES_F64_GUARD.begin() {
            *MACH_TYPES_TYPES_F64.p().m() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            MACH_TYPES_TYPES_F64_GUARD.end();
        }
        MACH_TYPES_TYPES_F64.p().cast()
    }

    #[inline]
    pub unsafe fn make_constant_f64(&self, raw: Ptr<RawMachineAssembler>, value: f64) -> Ptr<Node> {
        raw.float64_constant(value)
    }

    #[inline]
    pub unsafe fn load_input(&self, raw: Ptr<RawMachineAssembler>, base: Ptr<Node>, index: i32) -> Ptr<Node> {
        let offset = raw.int32_constant(index.wrapping_mul(size_of::<f64>() as i32));
        raw.load_with_index(machine_type_for_c_f64(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(&self, raw: Ptr<RawMachineAssembler>, value: Ptr<Node>) -> Ptr<Node> {
        let base = raw.pointer_constant(self.output.p().cast());
        let offset = raw.int32_constant(0);
        raw.store_node(machine_type_for_c_f64().representation(), base, offset, value, WriteBarrierKind::NoWriteBarrier)
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(&self) {
        let base: f64 = -111.25 * self.seed as f64;
        let mut j: i32 = 0;
        while j < self.count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *self.input.p().cast::<f64>().offset(j as isize).m() =
                256.0 + base + j as f64 + self.seed.wrapping_mul(13) as f64;
            j += 1;
        }
        self.m().output = f64::NAN;
        self.m().seed = self.seed.wrapping_add(1);
    }
}

impl ArgsBuffer<f32> {
    #[inline]
    pub unsafe fn mach_types() -> Ptr<MachineType> {
        let t = machine_type_for_c_f32();
        if MACH_TYPES_TYPES_F32_GUARD.begin() {
            *MACH_TYPES_TYPES_F32.p().m() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            MACH_TYPES_TYPES_F32_GUARD.end();
        }
        MACH_TYPES_TYPES_F32.p().cast()
    }

    #[inline]
    pub unsafe fn make_constant_f32(&self, raw: Ptr<RawMachineAssembler>, value: f32) -> Ptr<Node> {
        raw.float32_constant(value)
    }

    #[inline]
    pub unsafe fn load_input(&self, raw: Ptr<RawMachineAssembler>, base: Ptr<Node>, index: i32) -> Ptr<Node> {
        let offset = raw.int32_constant(index.wrapping_mul(size_of::<f32>() as i32));
        raw.load_with_index(machine_type_for_c_f32(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(&self, raw: Ptr<RawMachineAssembler>, value: Ptr<Node>) -> Ptr<Node> {
        let base = raw.pointer_constant(self.output.p().cast());
        let offset = raw.int32_constant(0);
        raw.store_node(machine_type_for_c_f32().representation(), base, offset, value, WriteBarrierKind::NoWriteBarrier)
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(&self) {
        let base: f64 = -33.25 * self.seed as f64;
        let mut j: i32 = 0;
        while j < self.count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *self.input.p().cast::<f32>().offset(j as isize).m() =
                (256.0 + base + j as f64 + self.seed.wrapping_mul(13) as f64) as f32;
            j += 1;
        }
        self.m().output = f32::NAN;
        self.m().seed = self.seed.wrapping_add(1);
    }
}

impl ArgsBuffer<isize> {
    #[inline]
    pub unsafe fn mach_types() -> Ptr<MachineType> {
        let t = machine_type_for_c_isize();
        if MACH_TYPES_TYPES_ISIZE_GUARD.begin() {
            *MACH_TYPES_TYPES_ISIZE.p().m() = [
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
                t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t, t,
            ];
            MACH_TYPES_TYPES_ISIZE_GUARD.end();
        }
        MACH_TYPES_TYPES_ISIZE.p().cast()
    }

    #[inline]
    pub unsafe fn make_constant_isize(&self, raw: Ptr<RawMachineAssembler>, value: isize) -> Ptr<Node> {
        raw.int64_constant(value)
    }

    #[inline]
    pub unsafe fn load_input(&self, raw: Ptr<RawMachineAssembler>, base: Ptr<Node>, index: i32) -> Ptr<Node> {
        let offset = raw.int32_constant(index.wrapping_mul(size_of::<isize>() as i32));
        raw.load_with_index(machine_type_for_c_isize(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(&self, raw: Ptr<RawMachineAssembler>, value: Ptr<Node>) -> Ptr<Node> {
        let base = raw.pointer_constant(self.output.p().cast());
        let offset = raw.int32_constant(0);
        raw.store_node(
            machine_type_for_c_isize().representation(),
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(&self) {
        let base = 11111111111111111u64.wrapping_mul(self.seed as u64) as usize;
        let mut j: i32 = 0;
        while j < self.count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *self.input.p().cast::<isize>().offset(j as isize).m() =
                256usize.wrapping_add(base).wrapping_add(j as usize).wrapping_add(self.seed.wrapping_mul(13) as usize)
                    as isize;
            j += 1;
        }
        self.m().output = -1;
        self.m().seed = self.seed.wrapping_add(1);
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
    pub unsafe fn make_constant(&self, raw: Ptr<RawMachineAssembler>, value: i32) -> Ptr<Node> {
        raw.int32_constant(value)
    }

    #[inline]
    pub unsafe fn load_input(&self, raw: Ptr<RawMachineAssembler>, base: Ptr<Node>, index: i32) -> Ptr<Node> {
        let offset = raw.int32_constant(index.wrapping_mul(size_of::<i32>() as i32));
        raw.load_with_index(machine_type_for_c_i32_i32(), base, offset)
    }

    #[inline]
    pub unsafe fn store_output(&self, raw: Ptr<RawMachineAssembler>, value: Ptr<Node>) -> Ptr<Node> {
        let base = raw.pointer_constant(self.output.p().cast());
        let offset = raw.int32_constant(0);
        raw.store_node(
            machine_type_for_c_i32_i32().representation(),
            base,
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        )
    }

    /// Computes the next set of inputs by updating the {input} array.
    pub unsafe fn mutate(&self) {
        let base: u32 = 1111111111u32.wrapping_mul(self.seed as u32);
        let mut j: i32 = 0;
        while j < self.count && j < ARGS_BUFFER_MAX_PARAM_COUNT {
            *self.input.p().cast::<i32>().offset(j as isize).m() =
                256u32.wrapping_add(base).wrapping_add(j as u32).wrapping_add(self.seed.wrapping_mul(13) as u32) as i32;
            j += 1;
        }
        self.m().output = -1;
        self.m().seed = self.seed.wrapping_add(1);
    }
}

pub trait Mutate: Sized {
    unsafe fn mutate(&self);
}

pub trait MachTypes: Sized {
    unsafe fn mach_types() -> Ptr<MachineType>;
}

rt::forward!(ArgsBuffer<f64> as MachTypes: mach_types() -> Ptr<MachineType> = Self::mach_types);
rt::forward!(ArgsBuffer<f32> as MachTypes: mach_types() -> Ptr<MachineType> = Self::mach_types);
rt::forward!(ArgsBuffer<isize> as MachTypes: mach_types() -> Ptr<MachineType> = Self::mach_types);
rt::forward!(ArgsBuffer<i32> as Mutate: mutate(&self) = Self::mutate);
rt::forward!(ArgsBuffer<isize> as Mutate: mutate(&self) = Self::mutate);
rt::forward!(ArgsBuffer<f32> as Mutate: mutate(&self) = Self::mutate);
rt::forward!(ArgsBuffer<f64> as Mutate: mutate(&self) = Self::mutate);

pub unsafe fn param_count(call_descriptor: Ptr<CallDescriptor>) -> i32 { call_descriptor.parameter_count() as i32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Computer<CType> {
    pub _empty: u8,
    pub _of: PhantomData<CType>,
}

impl Computer<f64> {
    #[inline]
    pub unsafe fn run(
        isolate: Ptr<Isolate>,
        desc: Ptr<CallDescriptor>,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut f64) -> f64>,
        seed: i32,
    ) {
        let num_params = param_count(desc);
        check_le!(num_params);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle_2<Code> = {
            // Build the graph for the computation.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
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
            rt::known(build)(desc.raw(), raw.raw());
            compile_graph(isolate, c"Compute".p(), desc, graph, raw.export_for_test())
        };
        rt::local!(csig = CSignatureOf::construct());
        rt::local!(io = ArgsBuffer::<f64>::construct(num_params, seed));
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
                rt::local!(graph = TFGraph::construct(zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    zone,
                    csig.base.base.p(),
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
                let target = raw.heap_constant(Handle_2::from_handle(inner));
                let inputs = zone.allocate_array::<Ptr<Node>>(num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize).m() = target;
                for i in 0..num_params {
                    *inputs
                        .offset({
                            let v_2 = input_count;
                            input_count = v_2.wrapping_add(1);
                            v_2
                        } as isize)
                        .m() = io.make_constant_f64(raw, *io.input.p().cast::<f64>().offset(i as isize));
                }
                let call = raw.call_n(desc, input_count, inputs);
                io.store_output(raw, call);
                raw.return_(raw.int32_constant(seed));
                <DirectHandle<Code>>::from_handle(compile_graph(
                    isolate,
                    c"Compute-wrapper-const".p(),
                    cdesc,
                    graph,
                    raw.export_for_test(),
                ))
            };
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
            // Run the code, checking it against the reference.
            let expected: f64 = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut f64);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
        }
        // buffer mode.
        let wrapper: DirectHandle<Code> = {
            // Wrap the above code with a callable function that loads from {input}.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
            rt::local!(graph = TFGraph::construct(zone));
            let cdesc = Linkage::get_simplified_c_descriptor(
                zone,
                csig.base.base.p(),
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
            let base = raw.pointer_constant(io.input.p().cast());
            let target = raw.heap_constant(Handle_2::from_handle(inner));
            let inputs = zone.allocate_array::<Ptr<Node>>((MAX_PARAM_COUNT + 1) as usize);
            let mut input_count: i32 = 0;
            let v = input_count;
            input_count = v.wrapping_add(1);
            *inputs.offset(v as isize).m() = target;
            for i in 0..num_params {
                *inputs
                    .offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize)
                    .m() = io.load_input(raw, base, i);
            }
            let call = raw.call_n(desc, input_count, inputs);
            io.store_output(raw, call);
            raw.return_(raw.int32_constant(seed));
            <DirectHandle<Code>>::from_handle(compile_graph(
                isolate,
                c"Compute-wrapper".p(),
                cdesc,
                graph,
                raw.export_for_test(),
            ))
        };
        rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
        // Run the code, checking it against the reference.
        for _ in 0..5i32 {
            let expected: f64 = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut f64);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
            io.mutate();
        }
    }
}

impl Computer<f32> {
    #[inline]
    pub unsafe fn run(
        isolate: Ptr<Isolate>,
        desc: Ptr<CallDescriptor>,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut f32) -> f32>,
        seed: i32,
    ) {
        let num_params = param_count(desc);
        check_le!(num_params);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle_2<Code> = {
            // Build the graph for the computation.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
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
            rt::known(build)(desc.raw(), raw.raw());
            compile_graph(isolate, c"Compute".p(), desc, graph, raw.export_for_test())
        };
        rt::local!(csig = CSignatureOf::construct());
        rt::local!(io = ArgsBuffer::<f32>::construct(num_params, seed));
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
                rt::local!(graph = TFGraph::construct(zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    zone,
                    csig.base.base.p(),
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
                let target = raw.heap_constant(Handle_2::from_handle(inner));
                let inputs = zone.allocate_array::<Ptr<Node>>(num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize).m() = target;
                for i in 0..num_params {
                    *inputs
                        .offset({
                            let v_2 = input_count;
                            input_count = v_2.wrapping_add(1);
                            v_2
                        } as isize)
                        .m() = io.make_constant_f32(raw, *io.input.p().cast::<f32>().offset(i as isize));
                }
                let call = raw.call_n(desc, input_count, inputs);
                io.store_output(raw, call);
                raw.return_(raw.int32_constant(seed));
                <DirectHandle<Code>>::from_handle(compile_graph(
                    isolate,
                    c"Compute-wrapper-const".p(),
                    cdesc,
                    graph,
                    raw.export_for_test(),
                ))
            };
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
            // Run the code, checking it against the reference.
            let expected: f32 = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut f32);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
        }
        // buffer mode.
        let wrapper: DirectHandle<Code> = {
            // Wrap the above code with a callable function that loads from {input}.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
            rt::local!(graph = TFGraph::construct(zone));
            let cdesc = Linkage::get_simplified_c_descriptor(
                zone,
                csig.base.base.p(),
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
            let base = raw.pointer_constant(io.input.p().cast());
            let target = raw.heap_constant(Handle_2::from_handle(inner));
            let inputs = zone.allocate_array::<Ptr<Node>>((MAX_PARAM_COUNT + 1) as usize);
            let mut input_count: i32 = 0;
            let v = input_count;
            input_count = v.wrapping_add(1);
            *inputs.offset(v as isize).m() = target;
            for i in 0..num_params {
                *inputs
                    .offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize)
                    .m() = io.load_input(raw, base, i);
            }
            let call = raw.call_n(desc, input_count, inputs);
            io.store_output(raw, call);
            raw.return_(raw.int32_constant(seed));
            <DirectHandle<Code>>::from_handle(compile_graph(
                isolate,
                c"Compute-wrapper".p(),
                cdesc,
                graph,
                raw.export_for_test(),
            ))
        };
        rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
        // Run the code, checking it against the reference.
        for _ in 0..5i32 {
            let expected: f32 = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut f32);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
            io.mutate();
        }
    }
}

impl Computer<i32> {
    #[inline]
    pub unsafe fn run(
        isolate: Ptr<Isolate>,
        desc: Ptr<CallDescriptor>,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut i32) -> i32>,
        seed: i32,
    ) {
        let num_params = param_count(desc);
        check_le!(num_params);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle_2<Code> = {
            // Build the graph for the computation.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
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
            rt::known(build)(desc.raw(), raw.raw());
            compile_graph(isolate, c"Compute".p(), desc, graph, raw.export_for_test())
        };
        rt::local!(csig = CSignatureOf::construct());
        rt::local!(io = ArgsBuffer::<i32>::construct(num_params, seed));
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
                rt::local!(graph = TFGraph::construct(zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    zone,
                    csig.base.base.p(),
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
                let target = raw.heap_constant(Handle_2::from_handle(inner));
                let inputs = zone.allocate_array::<Ptr<Node>>(num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize).m() = target;
                for i in 0..num_params {
                    *inputs
                        .offset({
                            let v_2 = input_count;
                            input_count = v_2.wrapping_add(1);
                            v_2
                        } as isize)
                        .m() = io.make_constant(raw, *io.input.p().cast::<i32>().offset(i as isize));
                }
                let call = raw.call_n(desc, input_count, inputs);
                io.store_output(raw, call);
                raw.return_(raw.int32_constant(seed));
                <DirectHandle<Code>>::from_handle(compile_graph(
                    isolate,
                    c"Compute-wrapper-const".p(),
                    cdesc,
                    graph,
                    raw.export_for_test(),
                ))
            };
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
            // Run the code, checking it against the reference.
            let expected: i32 = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut i32);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
        }
        // buffer mode.
        let wrapper: DirectHandle<Code> = {
            // Wrap the above code with a callable function that loads from {input}.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
            rt::local!(graph = TFGraph::construct(zone));
            let cdesc = Linkage::get_simplified_c_descriptor(
                zone,
                csig.base.base.p(),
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
            let base = raw.pointer_constant(io.input.p().cast());
            let target = raw.heap_constant(Handle_2::from_handle(inner));
            let inputs = zone.allocate_array::<Ptr<Node>>((MAX_PARAM_COUNT + 1) as usize);
            let mut input_count: i32 = 0;
            let v = input_count;
            input_count = v.wrapping_add(1);
            *inputs.offset(v as isize).m() = target;
            for i in 0..num_params {
                *inputs
                    .offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize)
                    .m() = io.load_input(raw, base, i);
            }
            let call = raw.call_n(desc, input_count, inputs);
            io.store_output(raw, call);
            raw.return_(raw.int32_constant(seed));
            <DirectHandle<Code>>::from_handle(compile_graph(
                isolate,
                c"Compute-wrapper".p(),
                cdesc,
                graph,
                raw.export_for_test(),
            ))
        };
        rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
        // Run the code, checking it against the reference.
        for _ in 0..5i32 {
            let expected: i32 = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut i32);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
            io.mutate();
        }
    }
}

impl Computer<isize> {
    #[inline]
    pub unsafe fn run(
        isolate: Ptr<Isolate>,
        desc: Ptr<CallDescriptor>,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut isize) -> isize>,
        seed: i32,
    ) {
        let num_params = param_count(desc);
        check_le!(num_params);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let inner: Handle_2<Code> = {
            // Build the graph for the computation.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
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
            rt::known(build)(desc.raw(), raw.raw());
            compile_graph(isolate, c"Compute".p(), desc, graph, raw.export_for_test())
        };
        rt::local!(csig = CSignatureOf::construct());
        rt::local!(io = ArgsBuffer::<isize>::construct(num_params, seed));
        {
            // constant mode.
            let wrapper: DirectHandle<Code> = {
                // Wrap the above code with a callable function that passes constants.
                rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
                rt::local!(graph = TFGraph::construct(zone));
                let cdesc = Linkage::get_simplified_c_descriptor(
                    zone,
                    csig.base.base.p(),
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
                let target = raw.heap_constant(Handle_2::from_handle(inner));
                let inputs = zone.allocate_array::<Ptr<Node>>(num_params.wrapping_add(1) as usize);
                let mut input_count: i32 = 0;
                let v = input_count;
                input_count = v.wrapping_add(1);
                *inputs.offset(v as isize).m() = target;
                for i in 0..num_params {
                    *inputs
                        .offset({
                            let v_2 = input_count;
                            input_count = v_2.wrapping_add(1);
                            v_2
                        } as isize)
                        .m() = io.make_constant_isize(raw, *io.input.p().cast::<isize>().offset(i as isize));
                }
                let call = raw.call_n(desc, input_count, inputs);
                io.store_output(raw, call);
                raw.return_(raw.int32_constant(seed));
                <DirectHandle<Code>>::from_handle(compile_graph(
                    isolate,
                    c"Compute-wrapper-const".p(),
                    cdesc,
                    graph,
                    raw.export_for_test(),
                ))
            };
            rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
            // Run the code, checking it against the reference.
            let expected: isize = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut isize);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
        }
        // buffer mode.
        let wrapper: DirectHandle<Code> = {
            // Wrap the above code with a callable function that loads from {input}.
            rt::object!(zone = Zone::construct(isolate.allocator(), c"Run".p()));
            rt::local!(graph = TFGraph::construct(zone));
            let cdesc = Linkage::get_simplified_c_descriptor(
                zone,
                csig.base.base.p(),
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
            let base = raw.pointer_constant(io.input.p().cast());
            let target = raw.heap_constant(Handle_2::from_handle(inner));
            let inputs = zone.allocate_array::<Ptr<Node>>((MAX_PARAM_COUNT + 1) as usize);
            let mut input_count: i32 = 0;
            let v = input_count;
            input_count = v.wrapping_add(1);
            *inputs.offset(v as isize).m() = target;
            for i in 0..num_params {
                *inputs
                    .offset({
                        let v_2 = input_count;
                        input_count = v_2.wrapping_add(1);
                        v_2
                    } as isize)
                    .m() = io.load_input(raw, base, i);
            }
            let call = raw.call_n(desc, input_count, inputs);
            io.store_output(raw, call);
            raw.return_(raw.int32_constant(seed));
            <DirectHandle<Code>>::from_handle(compile_graph(
                isolate,
                c"Compute-wrapper".p(),
                cdesc,
                graph,
                raw.export_for_test(),
            ))
        };
        rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
        // Run the code, checking it against the reference.
        for _ in 0..5i32 {
            let expected: isize = rt::known(compute)(desc.raw(), io.input.p().raw() as *mut isize);
            let check_seed = runnable.call();
            check_eq!(seed, check_seed, c"seed == check_seed");
            check_eq!(expected, io.output, c"expected == io.output");
            io.mutate();
        }
    }
}

rt::forward!(Computer<f64> as Run<f64>: run(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>, build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>, compute: Option<unsafe fn(*mut CallDescriptor, *mut f64) -> f64>, seed: i32) = Self::run);
rt::forward!(Computer<f32> as Run<f32>: run(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>, build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>, compute: Option<unsafe fn(*mut CallDescriptor, *mut f32) -> f32>, seed: i32) = Self::run);
rt::forward!(Computer<i32> as Run<i32>: run(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>, build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>, compute: Option<unsafe fn(*mut CallDescriptor, *mut i32) -> i32>, seed: i32) = Self::run);
rt::forward!(Computer<isize> as Run<isize>: run(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>, build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>, compute: Option<unsafe fn(*mut CallDescriptor, *mut isize) -> isize>, seed: i32) = Self::run);

pub unsafe fn test_int32_sub(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(zone = Zone::construct(isolate.allocator(), c"TestInt32Sub".p()));
    rt::local!(inner = GraphAndBuilders::construct(zone));
    // Build the add function.
    let b = inner;
    let start = b.graph().new_node_2(b.common().start(5));
    b.graph().set_start(start);
    let p0 = b.graph().new_node_with_node(b.common().parameter(0, Ptr::null()), start);
    let p1 = b.graph().new_node_with_node(b.common().parameter(1, Ptr::null()), start);
    let add = b.graph().new_node_with_2_nodes(b.machine().int32_sub(), p0, p1);
    let zero = b.graph().new_node_2(b.common().int32_constant(0));
    let ret_ = b.graph().new_node_with_4_nodes(b.common().return_(1), zero, add, start, start);
    b.graph().set_end(ret_);
    let inner_code = compile_graph(isolate, c"Int32Sub".p(), desc, inner.graph(), Ptr::null());
    let wrapper = wrap_with_c_function(isolate, inner_code, desc);
    let msig = desc.get_machine_signature(zone);
    rt::local!(runnable = CodeRunner::construct(isolate, wrapper, CSignature::from_machine(zone, msig).cast()));
    let range = ValueHelper::int32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = i.wrapping_sub(j);
            let result = runnable.call_with_2_args::<i32, i32>(i, j);
            check_eq!(expected, result, c"expected == result");
        }
    }
}

pub unsafe fn copy_twenty_int32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let num_params: i32 = 20;
    rt::local!(input, [i32; 20]);
    rt::local!(output, [i32; 20]);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let inner: Handle_2<Code> = {
        // Writes all parameters into the output buffer.
        rt::object!(zone = Zone::construct(isolate.allocator(), c"CopyTwentyInt32".p()));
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
        let base = raw.pointer_constant(output.cast());
        for i in 0..num_params {
            let offset = raw.int32_constant(i.wrapping_mul(size_of::<i32>() as i32));
            raw.store_node(
                MachineRepresentation::Word32,
                base,
                offset,
                raw.parameter(i as usize),
                WriteBarrierKind::NoWriteBarrier,
            );
        }
        raw.return_(raw.int32_constant(42));
        compile_graph(isolate, c"CopyTwentyInt32".p(), desc, graph, raw.export_for_test())
    };
    rt::local!(csig = CSignatureOf::construct());
    let wrapper: DirectHandle<Code> = {
        // Loads parameters from the input buffer and calls the above code.
        rt::object!(zone = Zone::construct(isolate.allocator(), c"CopyTwentyInt32".p()));
        rt::local!(graph = TFGraph::construct(zone));
        let cdesc = Linkage::get_simplified_c_descriptor(
            zone,
            csig.base.base.p(),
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
        let base = raw.pointer_constant(input.cast());
        let target = raw.heap_constant(Handle_2::from_handle(inner));
        let inputs = zone.allocate_array::<Ptr<Node>>(js_parameter_count(num_params) as usize);
        let mut input_count: i32 = 0;
        let v = input_count;
        input_count = v.wrapping_add(1);
        *inputs.offset(v as isize).m() = target;
        for i in 0..num_params {
            let offset = raw.int32_constant(i.wrapping_mul(size_of::<i32>() as i32));
            *inputs
                .offset({
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    v_2
                } as isize)
                .m() = raw.load_with_index(MachineType::Int32(), base, offset);
        }
        let call = raw.call_n(desc, input_count, inputs);
        raw.return_(call);
        <DirectHandle<Code>>::from_handle(compile_graph(
            isolate,
            c"CopyTwentyInt32-wrapper".p(),
            cdesc,
            graph,
            raw.export_for_test(),
        ))
    };
    rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
    // Run the code, checking it correctly implements the memcpy.
    for i in 0..5i32 {
        let base: u32 = 1111111111u32.wrapping_mul(i as u32);
        for j in 0..num_params {
            *input.cast::<i32>().offset(j as isize).m() = (base as i32).wrapping_add(13 * j);
        }
        rt::memset_inline(output.cast::<rt::c_void>(), 0i32, rt::len(output) * size_of::<i32>());
        check_eq!(42, runnable.call(), c"42 == runnable.Call()");
        for j in 0..num_params {
            check_eq!(
                *input.cast::<i32>().offset(j as isize),
                *output.cast::<i32>().offset(j as isize),
                c"input[j] == output[j]"
            );
        }
    }
}

pub unsafe fn test_run_int32_sub_with_ret(isolate: Ptr<Isolate>, retreg: i32) {
    let mut sig = Int32Signature::new(2);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"Test_RunInt32SubWithRet".p()));
    let pairs = RegisterPairs::new();
    while pairs.more() {
        let mut parray = rt::room!([i32; 2]);
        let mut rarray: [i32; 1] = [retreg];
        pairs.next(parray[0].p(), parray[1].p(), false);
        rt::object!(params = Allocator::construct(parray.p().cast(), 2, Ptr::null(), 0));
        rt::object!(rets = Allocator::construct(rarray.p().cast(), 1, Ptr::null(), 0));
        let config = RegisterConfig::new(params, rets);
        test_int32_sub(isolate, config.create(zone, sig.p().cast()));
    }
}

pub trait Run<CType>: Sized {
    unsafe fn run(
        isolate: Ptr<Isolate>,
        desc: Ptr<CallDescriptor>,
        build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
        compute: Option<unsafe fn(*mut CallDescriptor, *mut CType) -> CType>,
        seed: i32,
    );
}

pub unsafe fn run_computation<CType: Copy>(
    isolate: Ptr<Isolate>,
    desc: Ptr<CallDescriptor>,
    build: Option<unsafe fn(*mut CallDescriptor, *mut RawMachineAssembler)>,
    compute: Option<unsafe fn(*mut CallDescriptor, *mut CType) -> CType>,
    seed: i32,
) where
    Computer<CType>: Run<CType>,
{
    <Computer<CType> as Run<CType>>::run(isolate, desc, build, compute, seed);
}

pub static COEFF: rt::Global<[u32; 31]> = rt::Global::new([
    1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103, 107,
    109, 113,
]);

pub unsafe fn build_int32_weighted_sum(desc: Ptr<CallDescriptor>, raw: Ptr<RawMachineAssembler>) {
    let mut result = raw.int32_constant(0);
    let mut i: i32 = 0;
    while i < param_count(desc) {
        let term = raw.int32_mul(
            raw.parameter(i as usize),
            raw.int32_constant(*COEFF.p().cast::<u32>().offset(i as isize) as i32),
        );
        result = raw.int32_add(result, term);
        i += 1;
    }
    raw.return_(result);
}

pub unsafe fn build_int32_weighted_sum_plain(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_int32_weighted_sum(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_int32_weighted_sum(desc: Ptr<CallDescriptor>, input: Ptr<i32>) -> i32 {
    let mut result: u32 = 0;
    for i in 0..param_count(desc) {
        result = result
            .wrapping_add((*input.offset(i as isize) as u32).wrapping_mul(*COEFF.p().cast::<u32>().offset(i as isize)));
    }
    result as i32
}

pub unsafe fn compute_int32_weighted_sum_plain(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_int32_weighted_sum(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn test_int32_weighted_sum_of_size(isolate: Ptr<Isolate>, count: i32) {
    let mut sig = Int32Signature::new(count);
    for p0 in 0..NUM_REGISTERS as i32 {
        if RegisterConfiguration::default().is_allocatable_general_code(p0) {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"Test_Int32_WeightedSum_of_size".p()));
            let mut parray: [i32; 1] = [p0];
            let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
            rt::object!(params = Allocator::construct(parray.p().cast(), 1, Ptr::null(), 0));
            rt::object!(rets = Allocator::construct(rarray.p().cast(), 1, Ptr::null(), 0));
            let config = RegisterConfig::new(params, rets);
            let desc = config.create(zone, sig.p().cast());
            run_computation::<i32>(
                isolate,
                desc,
                Some(build_int32_weighted_sum_plain),
                Some(compute_int32_weighted_sum_plain),
                257i32.wrapping_add(count),
            );
        }
    }
}

pub unsafe fn build_select<const N: usize>(desc: Ptr<CallDescriptor>, raw: Ptr<RawMachineAssembler>) {
    raw.return_(raw.parameter(N));
}

pub unsafe fn build_select_plain_0(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<0>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_11(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<11>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_15(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<15>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_19(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<19>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_1(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<1>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_2(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<2>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_3(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<3>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_45(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<45>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_4(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<4>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_5(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<5>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_62(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<62>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_63(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<63>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_plain_6(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select::<6>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select<CType: Copy, const N: usize>(desc: Ptr<CallDescriptor>, inputs: Ptr<CType>) -> CType {
    *inputs.add(N)
}

pub unsafe fn compute_select_plain_0_f64(p0: *mut CallDescriptor, p1: *mut f64) -> f64 {
    compute_select::<_, 0>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_1_f64(p0: *mut CallDescriptor, p1: *mut f64) -> f64 {
    compute_select::<_, 1>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_2_f64(p0: *mut CallDescriptor, p1: *mut f64) -> f64 {
    compute_select::<_, 2>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_3_f64(p0: *mut CallDescriptor, p1: *mut f64) -> f64 {
    compute_select::<_, 3>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_4_f64(p0: *mut CallDescriptor, p1: *mut f64) -> f64 {
    compute_select::<_, 4>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_5_f64(p0: *mut CallDescriptor, p1: *mut f64) -> f64 {
    compute_select::<_, 5>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_0_f32(p0: *mut CallDescriptor, p1: *mut f32) -> f32 {
    compute_select::<_, 0>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_1_f32(p0: *mut CallDescriptor, p1: *mut f32) -> f32 {
    compute_select::<_, 1>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_2_f32(p0: *mut CallDescriptor, p1: *mut f32) -> f32 {
    compute_select::<_, 2>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_3_f32(p0: *mut CallDescriptor, p1: *mut f32) -> f32 {
    compute_select::<_, 3>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_4_f32(p0: *mut CallDescriptor, p1: *mut f32) -> f32 {
    compute_select::<_, 4>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_5_f32(p0: *mut CallDescriptor, p1: *mut f32) -> f32 {
    compute_select::<_, 5>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_0_i32(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 0>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_11(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 11>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_15(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 15>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_19(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 19>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_1_i32(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 1>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_2_i32(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 2>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_3_i32(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 3>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_45(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 45>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_4_i32(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 4>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_5_i32(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 5>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_62(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 62>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_63(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 63>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_6(p0: *mut CallDescriptor, p1: *mut i32) -> i32 {
    compute_select::<_, 6>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_0_isize(p0: *mut CallDescriptor, p1: *mut isize) -> isize {
    compute_select::<_, 0>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn compute_select_plain_1_isize(p0: *mut CallDescriptor, p1: *mut isize) -> isize {
    compute_select::<_, 1>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn run_select_0_f64(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_plain_0),
        Some(compute_select_plain_0_f64),
        (1044 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_1_f64(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_plain_1),
        Some(compute_select_plain_1_f64),
        (1044 + 1 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_2_f64(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 2 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_plain_2),
        Some(compute_select_plain_2_f64),
        (1044 + 2 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_3_f64(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 3 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_plain_3),
        Some(compute_select_plain_3_f64),
        (1044 + 3 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_4_f64(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 4 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_plain_4),
        Some(compute_select_plain_4_f64),
        (1044 + 4 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_5_f64(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 5 {
        return;
    }
    run_computation::<f64>(
        isolate,
        desc,
        Some(build_select_plain_5),
        Some(compute_select_plain_5_f64),
        (1044 + 5 + 3 * size_of::<f64>()) as i32,
    );
}

pub unsafe fn run_select_0_f32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_plain_0),
        Some(compute_select_plain_0_f32),
        (1044 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_1_f32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_plain_1),
        Some(compute_select_plain_1_f32),
        (1044 + 1 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_2_f32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 2 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_plain_2),
        Some(compute_select_plain_2_f32),
        (1044 + 2 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_3_f32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 3 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_plain_3),
        Some(compute_select_plain_3_f32),
        (1044 + 3 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_4_f32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 4 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_plain_4),
        Some(compute_select_plain_4_f32),
        (1044 + 4 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_5_f32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 5 {
        return;
    }
    run_computation::<f32>(
        isolate,
        desc,
        Some(build_select_plain_5),
        Some(compute_select_plain_5_f32),
        (1044 + 5 + 3 * size_of::<f32>()) as i32,
    );
}

pub unsafe fn run_select_0_i32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_0),
        Some(compute_select_plain_0_i32),
        (1044 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_11(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 11 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_11),
        Some(compute_select_plain_11),
        (1044 + 11 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_15(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 15 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_15),
        Some(compute_select_plain_15),
        (1044 + 15 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_19(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 19 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_19),
        Some(compute_select_plain_19),
        (1044 + 19 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_1_i32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_1),
        Some(compute_select_plain_1_i32),
        (1044 + 1 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_2_i32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 2 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_2),
        Some(compute_select_plain_2_i32),
        (1044 + 2 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_3_i32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 3 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_3),
        Some(compute_select_plain_3_i32),
        (1044 + 3 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_45(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 45 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_45),
        Some(compute_select_plain_45),
        (1044 + 45 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_4_i32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 4 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_4),
        Some(compute_select_plain_4_i32),
        (1044 + 4 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_5_i32(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 5 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_5),
        Some(compute_select_plain_5_i32),
        (1044 + 5 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_62(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 62 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_62),
        Some(compute_select_plain_62),
        (1044 + 62 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_63(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 63 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_63),
        Some(compute_select_plain_63),
        (1044 + 63 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_6(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 6 {
        return;
    }
    run_computation::<i32>(
        isolate,
        desc,
        Some(build_select_plain_6),
        Some(compute_select_plain_6),
        (1044 + 6 + 3 * size_of::<i32>()) as i32,
    );
}

pub unsafe fn run_select_0_isize(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 0 {
        return;
    }
    run_computation::<isize>(
        isolate,
        desc,
        Some(build_select_plain_0),
        Some(compute_select_plain_0_isize),
        (1044 + 3 * size_of::<isize>()) as i32,
    );
}

pub unsafe fn run_select_1_isize(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>) {
    let count = param_count(desc);
    if count <= 1 {
        return;
    }
    run_computation::<isize>(
        isolate,
        desc,
        Some(build_select_plain_1),
        Some(compute_select_plain_1_isize),
        (1044 + 1 + 3 * size_of::<isize>()) as i32,
    );
}

rt::forward!(Ptr<Isolate> as RunSelect<0>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_0_i32);
rt::forward!(Ptr<Isolate> as RunSelect<11>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_11);
rt::forward!(Ptr<Isolate> as RunSelect<15>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_15);
rt::forward!(Ptr<Isolate> as RunSelect<19>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_19);
rt::forward!(Ptr<Isolate> as RunSelect<1>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_1_i32);
rt::forward!(Ptr<Isolate> as RunSelect<2>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_2_i32);
rt::forward!(Ptr<Isolate> as RunSelect<3>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_3_i32);
rt::forward!(Ptr<Isolate> as RunSelect<45>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_45);
rt::forward!(Ptr<Isolate> as RunSelect<4>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_4_i32);
rt::forward!(Ptr<Isolate> as RunSelect<5>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_5_i32);
rt::forward!(Ptr<Isolate> as RunSelect<62>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_62);
rt::forward!(Ptr<Isolate> as RunSelect<63>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_63);
rt::forward!(Ptr<Isolate> as RunSelect<6>: run_select(isolate: Self, desc: Ptr<CallDescriptor>) = run_select_6);

pub trait RunSelect<const WHICH: i32>: Sized {
    unsafe fn run_select(isolate: Ptr<Isolate>, desc: Ptr<CallDescriptor>);
}

pub unsafe fn test_int32_select<const WHICH: i32>(isolate: Ptr<Isolate>)
where
    Ptr<Isolate>: RunSelect<WHICH>,
{
    let mut parray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    rt::object!(params = Allocator::construct(parray.p().cast(), 1, Ptr::null(), 0));
    rt::object!(rets = Allocator::construct(rarray.p().cast(), 1, Ptr::null(), 0));
    let config = RegisterConfig::new(params, rets);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"Test_Int32_Select".p()));
    let mut i: i32 = WHICH + 1;
    while i <= 64 {
        let mut sig = Int32Signature::new(i);
        let desc = config.create(zone, sig.p().cast());
        <Ptr<Isolate> as RunSelect<WHICH>>::run_select(isolate, desc);
        i += 1;
    }
}

pub unsafe fn build_select_with_call<const N: usize>(desc: Ptr<CallDescriptor>, raw: Ptr<RawMachineAssembler>) {
    let num_params = param_count(desc);
    check_le!(num_params);
    let inner: Handle_2<Code>;
    {
        let isolate = raw.isolate();
        // Build the actual select.
        rt::object!(zone = Zone::construct(isolate.allocator(), c"Build_Select_With_Call".p()));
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
        r.return_(r.parameter(N));
        inner = compile_graph(isolate, c"Select-indirection".p(), desc, graph, r.export_for_test());
        check!(!inner.base.is_null(), c"!inner.is_null()");
        check!(is_code_heap_object(inner.deref().base), c"IsCode(*inner)");
    }
    // Build a call to the function that does the select.
    let target = raw.heap_constant(Handle_2::from_handle(inner));
    let inputs = raw.zone().allocate_array::<Ptr<Node>>(num_params.wrapping_add(1) as usize);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *inputs.offset(v as isize).m() = target;
    for i in 0..num_params {
        *inputs
            .offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = raw.parameter(i as usize);
    }
    let call = raw.call_n(desc, input_count, inputs);
    raw.return_(call);
}

pub unsafe fn build_select_with_call_plain_0(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select_with_call::<0>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn build_select_with_call_plain_1(p0: *mut CallDescriptor, p1: *mut RawMachineAssembler) {
    build_select_with_call::<1>(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn mixed_param_test(isolate: Ptr<Isolate>, start: i32) {
    if RegisterConfiguration::default().num_double_registers() < 2 {
        return;
    }
    // Build machine signature
    let params = MIXED_PARAM_TEST_TYPES.p().cast::<MachineType>().offset(start as isize);
    let num_params = (rt::len(MIXED_PARAM_TEST_TYPES.p()) as i32).wrapping_sub(start);
    // Build call descriptor
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_general_code(0),
        RegisterConfiguration::default().get_allocatable_general_code(1),
    ];
    let mut rarray_gp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_double_code(0),
        RegisterConfiguration::default().get_allocatable_double_code(1),
    ];
    let mut rarray_fp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
    rt::object!(palloc = Allocator::construct(parray_gp.p().cast(), 2, parray_fp.p().cast(), 2));
    rt::object!(ralloc = Allocator::construct(rarray_gp.p().cast(), 1, rarray_fp.p().cast(), 1));
    let config = RegisterConfig::new(palloc, ralloc);
    for which in 0..num_params {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"MixedParamTest".p()));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, num_params as usize);
        builder.add_return(*params.offset(which as isize));
        for j in 0..num_params {
            builder.add_param(*params.offset(j as isize));
        }
        let sig = builder.get();
        let desc = config.create(zone, sig);
        let select: Handle_2<Code> = {
            // build the select.
            rt::object!(select_zone = Zone::construct(allocator, c"MixedParamTest".p()));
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
            raw.return_(raw.parameter(which as usize));
            compile_graph(isolate, c"Compute".p(), desc, graph, raw.export_for_test())
        };
        // call the select.
        rt::local!(bytes, [i8; DOUBLE_SIZE as usize]);
        rt::local!(output, rt::Align8<[i8; 8]>);
        let mut expected_size: i32 = 0;
        rt::local!(csig = CSignatureOf::construct());
        let wrapper: DirectHandle<Code>;
        let expected_ret: i32;
        {
            // Wrap the select code with a callable function that passes constants.
            rt::object!(wrap_zone = Zone::construct(allocator, c"MixedParamTest".p()));
            rt::local!(graph = TFGraph::construct(wrap_zone));
            let cdesc = Linkage::get_simplified_c_descriptor(
                wrap_zone,
                csig.base.base.p(),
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
            let target = raw.heap_constant(Handle_2::from_handle(select));
            let inputs = wrap_zone.allocate_array::<Ptr<Node>>(num_params.wrapping_add(1) as usize);
            let mut input_count: i32 = 0;
            let v = input_count;
            input_count = v.wrapping_add(1);
            *inputs.offset(v as isize).m() = target;
            let mut constant: isize = 0x0102030405060708;
            for i in 0..num_params {
                let param_type = sig.get_param(i as usize);
                let mut konst: Ptr<Node> = Ptr::null();
                if param_type.eq(MachineType::Int32()) {
                    let mut value: [i32; 1] = [constant as i32];
                    konst = raw.int32_constant(value[0]);
                    if i == which {
                        expected_size = 4;
                        rt::memcpy(bytes.cast::<rt::c_void>(), value.p().cast::<rt::c_void>(), 4i32 as usize);
                    }
                }
                if param_type.eq(MachineType::Int64()) {
                    let mut value: [isize; 1] = [constant];
                    konst = raw.int64_constant(value[0]);
                    if i == which {
                        expected_size = 8;
                        rt::memcpy(bytes.cast::<rt::c_void>(), value.p().cast::<rt::c_void>(), 8i32 as usize);
                    }
                }
                if param_type.eq(MachineType::Float32()) {
                    let mut value: [f32; 1] = [constant as f32];
                    konst = raw.float32_constant(value[0]);
                    if i == which {
                        expected_size = 4;
                        rt::memcpy(bytes.cast::<rt::c_void>(), value.p().cast::<rt::c_void>(), 4i32 as usize);
                    }
                }
                if param_type.eq(MachineType::Float64()) {
                    let mut value: [f64; 1] = [constant as f64];
                    konst = raw.float64_constant(value[0]);
                    if i == which {
                        expected_size = 8;
                        rt::memcpy(bytes.cast::<rt::c_void>(), value.p().cast::<rt::c_void>(), 8i32 as usize);
                    }
                }
                check_not_null!(konst, c"(konst) != nullptr");
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                *inputs.offset(v_2 as isize).m() = konst;
                let increment: isize = 0x1010101010101010;
                constant = add_with_wraparound_isize(constant, increment);
            }
            let call = raw.call_n(desc, input_count, inputs);
            raw.store_to_pointer((*output).0.p().cast(), sig.get_return(0).representation(), call);
            expected_ret = constant as i32;
            raw.return_(raw.int32_constant(expected_ret));
            wrapper = <DirectHandle<Code>>::from_handle(compile_graph(
                isolate,
                c"Select-mixed-wrapper-const".p(),
                cdesc,
                graph,
                raw.export_for_test(),
            ));
        }
        rt::local!(runnable = CodeRunner::construct(isolate, wrapper, csig.base.base.p()));
        check_eq!(expected_ret, runnable.call(), c"expected_ret == runnable.Call()");
        for i in 0..expected_size {
            let _cmp = *bytes.cast::<i8>().offset(i as isize) == *(*output).0.p().cast::<i8>().offset(i as isize);
            rt::check!(_cmp, v8_fatal, c"static_cast<int>(bytes[i]) == static_cast<int>(output[i])");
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

pub unsafe fn test_stack_slot_f64(isolate: Ptr<Isolate>, slot_type: MachineType, expected: f64) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::default().num_allocatable_double_registers() < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_general_code(0),
        RegisterConfiguration::default().get_allocatable_general_code(1),
    ];
    let mut rarray_gp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_double_code(0),
        RegisterConfiguration::default().get_allocatable_double_code(1),
    ];
    let mut rarray_fp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
    rt::object!(palloc = Allocator::construct(parray_gp.p().cast(), 2, parray_fp.p().cast(), 2));
    rt::object!(ralloc = Allocator::construct(rarray_gp.p().cast(), 1, rarray_fp.p().cast(), 1));
    let config = RegisterConfig::new(palloc, ralloc);
    rt::object!(zone = Zone::construct(isolate.allocator(), c"TestStackSlot".p()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 12);
    builder.add_return(MachineType::Int32());
    for _ in 0..10i32 {
        builder.add_param(MachineType::Int32());
    }
    builder.add_param(slot_type);
    builder.add_param(MachineType::Pointer());
    let sig = builder.get();
    let desc = config.create(zone, sig);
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
    g.store(slot_type.representation(), g.parameter(11), g.parameter(10), WriteBarrierKind::NoWriteBarrier);
    g.return_(g.parameter(9));
    let inner = compile_graph(isolate, c"Compute".p(), desc, graph, g.export_for_test());
    // Create function f with a stack slot which calls the inner function g.
    rt::object!(f = BufferedRawMachineAssemblerTester::<f64>::construct_with_arg(isolate, zone, slot_type));
    let target = f.base_raw_machine_assembler.heap_constant(Handle_2::from_handle(inner));
    let stack_slot = f.base_raw_machine_assembler.stack_slot(slot_type.representation(), 0);
    rt::local!(nodes, [Ptr<Node>; 14]);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v as isize).m() = target;
    for i in 0..10i32 {
        *nodes
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = f.base_raw_machine_assembler.int32_constant(i);
    }
    let v_2 = input_count;
    input_count = v_2.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_2 as isize).m() = f.parameter(0);
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_3 as isize).m() = stack_slot;
    f.base_raw_machine_assembler.call_n(desc, input_count, nodes.cast());
    f.return_f64(f.base_raw_machine_assembler.load_with_index(
        slot_type,
        stack_slot,
        f.base_raw_machine_assembler.int_ptr_constant(0),
    ));
    check_eq!(expected, f.call(expected), c"expected == f.Call(expected)");
}

pub unsafe fn test_stack_slot_f32(isolate: Ptr<Isolate>, slot_type: MachineType, expected: f32) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::default().num_allocatable_double_registers() < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_general_code(0),
        RegisterConfiguration::default().get_allocatable_general_code(1),
    ];
    let mut rarray_gp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_double_code(0),
        RegisterConfiguration::default().get_allocatable_double_code(1),
    ];
    let mut rarray_fp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
    rt::object!(palloc = Allocator::construct(parray_gp.p().cast(), 2, parray_fp.p().cast(), 2));
    rt::object!(ralloc = Allocator::construct(rarray_gp.p().cast(), 1, rarray_fp.p().cast(), 1));
    let config = RegisterConfig::new(palloc, ralloc);
    rt::object!(zone = Zone::construct(isolate.allocator(), c"TestStackSlot".p()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 12);
    builder.add_return(MachineType::Int32());
    for _ in 0..10i32 {
        builder.add_param(MachineType::Int32());
    }
    builder.add_param(slot_type);
    builder.add_param(MachineType::Pointer());
    let sig = builder.get();
    let desc = config.create(zone, sig);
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
    g.store(slot_type.representation(), g.parameter(11), g.parameter(10), WriteBarrierKind::NoWriteBarrier);
    g.return_(g.parameter(9));
    let inner = compile_graph(isolate, c"Compute".p(), desc, graph, g.export_for_test());
    // Create function f with a stack slot which calls the inner function g.
    rt::object!(f = BufferedRawMachineAssemblerTester::<f32>::construct_with_arg(isolate, zone, slot_type));
    let target = f.base_raw_machine_assembler.heap_constant(Handle_2::from_handle(inner));
    let stack_slot = f.base_raw_machine_assembler.stack_slot(slot_type.representation(), 0);
    rt::local!(nodes, [Ptr<Node>; 14]);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v as isize).m() = target;
    for i in 0..10i32 {
        *nodes
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = f.base_raw_machine_assembler.int32_constant(i);
    }
    let v_2 = input_count;
    input_count = v_2.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_2 as isize).m() = f.parameter(0);
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_3 as isize).m() = stack_slot;
    f.base_raw_machine_assembler.call_n(desc, input_count, nodes.cast());
    f.return_f32(f.base_raw_machine_assembler.load_with_index(
        slot_type,
        stack_slot,
        f.base_raw_machine_assembler.int_ptr_constant(0),
    ));
    check_eq!(expected, f.call(expected), c"expected == f.Call(expected)");
}

pub unsafe fn test_stack_slot_i32(isolate: Ptr<Isolate>, slot_type: MachineType, expected: i32) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::default().num_allocatable_double_registers() < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_general_code(0),
        RegisterConfiguration::default().get_allocatable_general_code(1),
    ];
    let mut rarray_gp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_double_code(0),
        RegisterConfiguration::default().get_allocatable_double_code(1),
    ];
    let mut rarray_fp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
    rt::object!(palloc = Allocator::construct(parray_gp.p().cast(), 2, parray_fp.p().cast(), 2));
    rt::object!(ralloc = Allocator::construct(rarray_gp.p().cast(), 1, rarray_fp.p().cast(), 1));
    let config = RegisterConfig::new(palloc, ralloc);
    rt::object!(zone = Zone::construct(isolate.allocator(), c"TestStackSlot".p()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 12);
    builder.add_return(MachineType::Int32());
    for _ in 0..10i32 {
        builder.add_param(MachineType::Int32());
    }
    builder.add_param(slot_type);
    builder.add_param(MachineType::Pointer());
    let sig = builder.get();
    let desc = config.create(zone, sig);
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
    g.store(slot_type.representation(), g.parameter(11), g.parameter(10), WriteBarrierKind::NoWriteBarrier);
    g.return_(g.parameter(9));
    let inner = compile_graph(isolate, c"Compute".p(), desc, graph, g.export_for_test());
    // Create function f with a stack slot which calls the inner function g.
    rt::object!(f = BufferedRawMachineAssemblerTester::<i32>::construct_with_arg(isolate, zone, slot_type));
    let target = f.base_raw_machine_assembler.heap_constant(Handle_2::from_handle(inner));
    let stack_slot = f.base_raw_machine_assembler.stack_slot(slot_type.representation(), 0);
    rt::local!(nodes, [Ptr<Node>; 14]);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v as isize).m() = target;
    for i in 0..10i32 {
        *nodes
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = f.base_raw_machine_assembler.int32_constant(i);
    }
    let v_2 = input_count;
    input_count = v_2.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_2 as isize).m() = f.parameter(0);
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_3 as isize).m() = stack_slot;
    f.base_raw_machine_assembler.call_n(desc, input_count, nodes.cast());
    f.return_i32(f.base_raw_machine_assembler.load_with_index(
        slot_type,
        stack_slot,
        f.base_raw_machine_assembler.int_ptr_constant(0),
    ));
    check_eq!(expected, f.call(expected), c"expected == f.Call(expected)");
}

pub unsafe fn test_stack_slot_isize(isolate: Ptr<Isolate>, slot_type: MachineType, expected: isize) {
    // Test: Generate with a function f which reserves a stack slot, call an inner
    // function g from f which writes into the stack slot of f.

    if RegisterConfiguration::default().num_allocatable_double_registers() < 2 {
        return;
    }
    // Lots of code to generate the build descriptor for the inner function.
    let mut parray_gp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_general_code(0),
        RegisterConfiguration::default().get_allocatable_general_code(1),
    ];
    let mut rarray_gp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
    let mut parray_fp: [i32; 2] = [
        RegisterConfiguration::default().get_allocatable_double_code(0),
        RegisterConfiguration::default().get_allocatable_double_code(1),
    ];
    let mut rarray_fp: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
    rt::object!(palloc = Allocator::construct(parray_gp.p().cast(), 2, parray_fp.p().cast(), 2));
    rt::object!(ralloc = Allocator::construct(rarray_gp.p().cast(), 1, rarray_fp.p().cast(), 1));
    let config = RegisterConfig::new(palloc, ralloc);
    rt::object!(zone = Zone::construct(isolate.allocator(), c"TestStackSlot".p()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 12);
    builder.add_return(MachineType::Int32());
    for _ in 0..10i32 {
        builder.add_param(MachineType::Int32());
    }
    builder.add_param(slot_type);
    builder.add_param(MachineType::Pointer());
    let sig = builder.get();
    let desc = config.create(zone, sig);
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
    g.store(slot_type.representation(), g.parameter(11), g.parameter(10), WriteBarrierKind::NoWriteBarrier);
    g.return_(g.parameter(9));
    let inner = compile_graph(isolate, c"Compute".p(), desc, graph, g.export_for_test());
    // Create function f with a stack slot which calls the inner function g.
    rt::object!(f = BufferedRawMachineAssemblerTester::<isize>::construct_with_arg(isolate, zone, slot_type));
    let target = f.base_raw_machine_assembler.heap_constant(Handle_2::from_handle(inner));
    let stack_slot = f.base_raw_machine_assembler.stack_slot(slot_type.representation(), 0);
    rt::local!(nodes, [Ptr<Node>; 14]);
    let mut input_count: i32 = 0;
    let v = input_count;
    input_count = v.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v as isize).m() = target;
    for i in 0..10i32 {
        *nodes
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = f.base_raw_machine_assembler.int32_constant(i);
    }
    let v_2 = input_count;
    input_count = v_2.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_2 as isize).m() = f.parameter(0);
    let v_3 = input_count;
    input_count = v_3.wrapping_add(1);
    *nodes.cast::<Ptr<Node>>().offset(v_3 as isize).m() = stack_slot;
    f.base_raw_machine_assembler.call_n(desc, input_count, nodes.cast());
    f.return_isize(f.base_raw_machine_assembler.load_with_index(
        slot_type,
        stack_slot,
        f.base_raw_machine_assembler.int_ptr_constant(0),
    ));
    check_eq!(expected, f.call(expected), c"expected == f.Call(expected)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test {
    pub unsafe fn test_body(&self) {
        if 0 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(0) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 0);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 955), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs0Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_0_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs0TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test {
    pub unsafe fn test_body(&self) {
        if 1 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(1) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 1);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 956)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 956), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 956), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs1Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_1_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test {
    pub unsafe fn test_body(&self) {
        if 2 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(2) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 2);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 957)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 957), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 957), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs2Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_2_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test {
    pub unsafe fn test_body(&self) {
        if 3 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(3) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 3);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 958)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 958), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 958), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs3Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_3_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs3TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test {
    pub unsafe fn test_body(&self) {
        if 4 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(4) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 4);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_4_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 959)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 959), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 959), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs4Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_4_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs4TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test {
    pub unsafe fn test_body(&self) {
        if 5 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(5) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 5);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_5_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 960)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 960), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 960), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs5Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_5_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs5TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test {
    pub unsafe fn test_body(&self) {
        if 6 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(6) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 6);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_6_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 961)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 961), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 961), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs6Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_6_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs6TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test {
    pub unsafe fn test_body(&self) {
        if 7 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(7) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 7);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_7_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 962)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 962), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 962), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs7Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_7_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs7TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test {
    pub unsafe fn test_body(&self) {
        if 8 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(8) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 8);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_8_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 963)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 963), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 963), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs8Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_8_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs8TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test {
    pub unsafe fn test_body(&self) {
        if 9 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(9) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 9);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_9_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 964)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 964), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 964), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs9Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_9_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs9TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test {
    pub unsafe fn test_body(&self) {
        if 10 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(10) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 10);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_10_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 965)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 965), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 965), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs10Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_10_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs10Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs10TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test {
    pub unsafe fn test_body(&self) {
        if 11 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(11) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 11);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_11_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_11_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_11_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_11".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 966)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 966), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 966), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs11Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_11_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs11Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS11_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs11TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test {
    pub unsafe fn test_body(&self) {
        if 12 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(12) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 12);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_12_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_12_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_12_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_12".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 967)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 967), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 967), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs12Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_12_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs12Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS12_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs12TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test {
    pub unsafe fn test_body(&self) {
        if 13 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(13) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 13);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_13_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_13_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_13_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_13".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 968)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 968), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 968), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs13Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_13_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs13Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS13_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs13TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test {
    pub unsafe fn test_body(&self) {
        if 14 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(14) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 14);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_14_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_14_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_14_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_14".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 969)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 969), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 969), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs14Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_14_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs14Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS14_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs14TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test {
    pub unsafe fn test_body(&self) {
        if 15 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(15) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 15);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_15_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_15_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_15_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_15".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 970)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 970), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 970), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs15Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_15_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs15Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS15_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs15TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test {
    pub unsafe fn test_body(&self) {
        if 16 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(16) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 16);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_16_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 971)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 971), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 971), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs16Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_16_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs16TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test {
    pub unsafe fn test_body(&self) {
        if 17 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(17) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 17);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_17_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_17_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_17_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_17".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 972)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 972), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 972), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs17Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_17_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs17Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS17_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs17TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test {
    pub unsafe fn test_body(&self) {
        if 18 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(18) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 18);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_18_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_18_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_18_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_18".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 973)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 973), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 973), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs18Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_18_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs18Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS18_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs18TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test {
    pub unsafe fn test_body(&self) {
        if 19 < NUM_REGISTERS && RegisterConfiguration::default().is_allocatable_general_code(19) {
            test_run_int32_sub_with_ret(TestWithIsolate::i_isolate(self), 19);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_19_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_pairs_19_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS_19_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_pairs_19".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 974)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 974), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 974), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatablePairs19Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test>::new_run_native_calls_test_run_int32_sub_all_allocatable_pairs_19_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatablePairs19Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_PAIRS19_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatablePairs19TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32SubAllAllocatableSingleTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32SubAllAllocatableSingleTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32SubAllAllocatableSingleTest {
    pub unsafe fn test_body(&self) {
        let mut sig = Int32Signature::new(2);
        let pairs = RegisterPairs::new();
        while pairs.more() {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let mut parray = rt::room!([i32; 1]);
            let mut rarray = rt::room!([i32; 1]);
            pairs.next(rarray[0].p(), parray[0].p(), true);
            rt::object!(params = Allocator::construct(parray.p().cast(), 1, Ptr::null(), 0));
            rt::object!(rets = Allocator::construct(rarray.p().cast(), 1, Ptr::null(), 0));
            let config = RegisterConfig::new(params, rets);
            test_int32_sub(TestWithIsolate::i_isolate(self), config.create(zone, sig.p().cast()));
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_sub_all_allocatable_single_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32Sub_all_allocatable_single".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 976)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 976), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 976), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32SubAllAllocatableSingleTest>(TestFactoryImpl::<RunNativeCallsTestRunInt32SubAllAllocatableSingleTest>::new_run_native_calls_test_run_int32_sub_all_allocatable_single_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32SubAllAllocatableSingleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SUB_ALL_ALLOCATABLE_SINGLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32SubAllAllocatableSingleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest {
    pub unsafe fn test_body(&self) {
        let mut sig = Int32Signature::new(20);
        let pairs = RegisterPairs::new();
        while pairs.more() {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let mut parray = rt::room!([i32; 2]);
            let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
            pairs.next(parray[0].p(), parray[1].p(), false);
            rt::object!(params = Allocator::construct(parray.p().cast(), 2, Ptr::null(), 0));
            rt::object!(rets = Allocator::construct(rarray.p().cast(), 1, Ptr::null(), 0));
            let config = RegisterConfig::new(params, rets);
            copy_twenty_int32(TestWithIsolate::i_isolate(self), config.create(zone, sig.p().cast()));
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_copy_twenty_int32_all_allocatable_pairs_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_CopyTwentyInt32_all_allocatable_pairs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 992)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 992), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 992), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest>(TestFactoryImpl::<RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest>::new_run_native_calls_test_run_copy_twenty_int32_all_allocatable_pairs_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_COPY_TWENTY_INT32_ALL_ALLOCATABLE_PAIRS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunCopyTwentyInt32AllAllocatablePairsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum1Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum1Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 1); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1015)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1015), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1015), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum1Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum1Test>::new_run_native_calls_test_run_int32_weighted_sum_1_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum2Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum2Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 2); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1016)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1016), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1016), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum2Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum2Test>::new_run_native_calls_test_run_int32_weighted_sum_2_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum3Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum3Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 3); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1017)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1017), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1017), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum3Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum3Test>::new_run_native_calls_test_run_int32_weighted_sum_3_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum3TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum4Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum4Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum4Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 4); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_4_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1018)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1018), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1018), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum4Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum4Test>::new_run_native_calls_test_run_int32_weighted_sum_4_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum4TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum5Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum5Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum5Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 5); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_5_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1019)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1019), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1019), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum5Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum5Test>::new_run_native_calls_test_run_int32_weighted_sum_5_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum5TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum7Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum7Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum7Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 7); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_7_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1020)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1020), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1020), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum7Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum7Test>::new_run_native_calls_test_run_int32_weighted_sum_7_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum7TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum9Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum9Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum9Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 9); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_9_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1021)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1021), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1021), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum9Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum9Test>::new_run_native_calls_test_run_int32_weighted_sum_9_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum9TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum11Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum11Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum11Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 11); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_11_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_11_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_11_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_11".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1022)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1022), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1022), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum11Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum11Test>::new_run_native_calls_test_run_int32_weighted_sum_11_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum11Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM11_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum11TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum17Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum17Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum17Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 17); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_17_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_17_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_17_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_17".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1023)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1023), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1023), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum17Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum17Test>::new_run_native_calls_test_run_int32_weighted_sum_17_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum17Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM17_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum17TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32WeightedSum19Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32WeightedSum19Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32WeightedSum19Test {
    pub unsafe fn test_body(&self) { test_int32_weighted_sum_of_size(TestWithIsolate::i_isolate(self), 19); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_19_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_weighted_sum_19_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM_19_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_WeightedSum_19".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1024)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1024), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1024), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32WeightedSum19Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32WeightedSum19Test>::new_run_native_calls_test_run_int32_weighted_sum_19_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32WeightedSum19Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_WEIGHTED_SUM19_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32WeightedSum19TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select0Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select0Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select0Test {
    pub unsafe fn test_body(&self) { test_int32_select::<0>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_0_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1032)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1032), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1032), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select0Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select0Test>::new_run_native_calls_test_run_int32_select_0_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select0TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select1Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select1Test {
    pub unsafe fn test_body(&self) { test_int32_select::<1>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1033)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1033), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1033), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select1Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select1Test>::new_run_native_calls_test_run_int32_select_1_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select2Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select2Test {
    pub unsafe fn test_body(&self) { test_int32_select::<2>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1034)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1034), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1034), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select2Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select2Test>::new_run_native_calls_test_run_int32_select_2_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select3Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select3Test {
    pub unsafe fn test_body(&self) { test_int32_select::<3>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1035)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1035), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1035), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select3Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select3Test>::new_run_native_calls_test_run_int32_select_3_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select3TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select4Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select4Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select4Test {
    pub unsafe fn test_body(&self) { test_int32_select::<4>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_4_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1036)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1036), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1036), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select4Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select4Test>::new_run_native_calls_test_run_int32_select_4_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select4TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select5Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select5Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select5Test {
    pub unsafe fn test_body(&self) { test_int32_select::<5>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_5_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1037)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1037), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1037), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select5Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select5Test>::new_run_native_calls_test_run_int32_select_5_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select5TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select6Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select6Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select6Test {
    pub unsafe fn test_body(&self) { test_int32_select::<6>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_6_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1038)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1038), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1038), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select6Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select6Test>::new_run_native_calls_test_run_int32_select_6_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select6TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select11Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select11Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select11Test {
    pub unsafe fn test_body(&self) { test_int32_select::<11>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_11_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_11_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_11_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_11".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1039)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1039), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1039), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select11Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select11Test>::new_run_native_calls_test_run_int32_select_11_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select11Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT11_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select11TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select15Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select15Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select15Test {
    pub unsafe fn test_body(&self) { test_int32_select::<15>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_15_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_15_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_15_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_15".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1040)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1040), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1040), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select15Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select15Test>::new_run_native_calls_test_run_int32_select_15_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select15Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT15_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select15TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select19Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select19Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select19Test {
    pub unsafe fn test_body(&self) { test_int32_select::<19>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_19_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_19_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_19_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_19".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1041)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1041), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1041), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select19Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select19Test>::new_run_native_calls_test_run_int32_select_19_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select19Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT19_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select19TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select45Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select45Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select45Test {
    pub unsafe fn test_body(&self) { test_int32_select::<45>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_45_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_45_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_45_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_45".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1042)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1042), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1042), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select45Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select45Test>::new_run_native_calls_test_run_int32_select_45_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select45Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT45_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select45TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select62Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select62Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select62Test {
    pub unsafe fn test_body(&self) { test_int32_select::<62>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_62_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_62_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_62_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_62".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1043)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1043), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1043), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select62Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select62Test>::new_run_native_calls_test_run_int32_select_62_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select62Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT62_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select62TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunInt32Select63Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunInt32Select63Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunInt32Select63Test {
    pub unsafe fn test_body(&self) { test_int32_select::<63>(TestWithIsolate::i_isolate(self)); }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_63_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_int32_select_63_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT_63_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_Int32_Select_63".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1044)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1044), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1044), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunInt32Select63Test>(TestFactoryImpl::<RunNativeCallsTestRunInt32Select63Test>::new_run_native_calls_test_run_int32_select_63_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunInt32Select63Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_INT32_SELECT63_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunInt32Select63TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestInt64SelectRegistersTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestInt64SelectRegistersTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestInt64SelectRegistersTest {
    pub unsafe fn test_body(&self) {
        if RegisterConfiguration::default().num_allocatable_general_registers() < 2 {
            return;
        }
        // TODO(titzer): int64 on 32-bit platforms
        if SYSTEM_POINTER_SIZE < 8 {
            return;
        }
        let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_general_code(0)];
        let mut sig = ArgsBufferSig::<isize>::new(2);
        let pairs = RegisterPairs::new();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        while pairs.more() {
            let mut parray = rt::room!([i32; 2]);
            pairs.next(parray[0].p(), parray[1].p(), false);
            rt::object!(params = Allocator::construct(parray.p().cast(), 2, Ptr::null(), 0));
            rt::object!(rets = Allocator::construct(rarray.p().cast(), 1, Ptr::null(), 0));
            let config = RegisterConfig::new(params, rets);
            let desc = config.create(zone, sig.p().cast());
            run_select_0_isize(TestWithIsolate::i_isolate(self), desc);
            run_select_1_isize(TestWithIsolate::i_isolate(self), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_int64_select_registers_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int64Select_registers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1046)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1046), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1046), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestInt64SelectRegistersTest>(TestFactoryImpl::<RunNativeCallsTestInt64SelectRegistersTest>::new_run_native_calls_test_int64_select_registers_test())).0).release().cast())
    };
}

impl RunNativeCallsTestInt64SelectRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_INT64_SELECT_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestInt64SelectRegistersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat32SelectRegistersTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestFloat32SelectRegistersTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestFloat32SelectRegistersTest {
    pub unsafe fn test_body(&self) {
        if RegisterConfiguration::default().num_allocatable_double_registers() < 2 {
            return;
        }
        let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_float_code(0)];
        let mut sig = ArgsBufferSig::<f32>::new(2);
        // Although we want to create 32-bit float register parameters for this test,
        // wasm::LinkageAllocator (used by RegisterConfig below) expects an array of
        // double registers. On arm, it uses this array to allocate a D register
        // first, and remaps it to an (even-numbered) S register if a Float32 was
        // requested (see wasm::LinkageAllocator::next_fp_reg).
        let pairs = Float64RegisterPairs::new();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        while pairs.more() {
            let mut parray = rt::room!([i32; 2]);
            pairs.next(parray[0].p(), parray[1].p(), false);
            rt::object!(params = Allocator::construct(Ptr::null(), 0, parray.p().cast(), 2));
            rt::object!(rets = Allocator::construct(Ptr::null(), 0, rarray.p().cast(), 1));
            let config = RegisterConfig::new(params, rets);
            let desc = config.create(zone, sig.p().cast());
            run_select_0_f32(TestWithIsolate::i_isolate(self), desc);
            run_select_1_f32(TestWithIsolate::i_isolate(self), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float32_select_registers_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32Select_registers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1072)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1072), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1072), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestFloat32SelectRegistersTest>(TestFactoryImpl::<RunNativeCallsTestFloat32SelectRegistersTest>::new_run_native_calls_test_float32_select_registers_test())).0).release().cast())
    };
}

impl RunNativeCallsTestFloat32SelectRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestFloat32SelectRegistersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64SelectRegistersTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestFloat64SelectRegistersTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestFloat64SelectRegistersTest {
    pub unsafe fn test_body(&self) {
        if RegisterConfiguration::default().num_allocatable_double_registers() < 2 {
            return;
        }
        if RegisterConfiguration::default().num_allocatable_general_registers() < 2 {
            return;
        }
        let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
        let mut sig = ArgsBufferSig::<f64>::new(2);
        let pairs = Float64RegisterPairs::new();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        while pairs.more() {
            let mut parray = rt::room!([i32; 2]);
            pairs.next(parray[0].p(), parray[1].p(), false);
            rt::object!(params = Allocator::construct(Ptr::null(), 0, parray.p().cast(), 2));
            rt::object!(rets = Allocator::construct(Ptr::null(), 0, rarray.p().cast(), 1));
            let config = RegisterConfig::new(params, rets);
            let desc = config.create(zone, sig.p().cast());
            run_select_0_f64(TestWithIsolate::i_isolate(self), desc);
            run_select_1_f64(TestWithIsolate::i_isolate(self), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float64_select_registers_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64Select_registers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1102)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1102), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1102), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestFloat64SelectRegistersTest>(TestFactoryImpl::<RunNativeCallsTestFloat64SelectRegistersTest>::new_run_native_calls_test_float64_select_registers_test())).0).release().cast())
    };
}

impl RunNativeCallsTestFloat64SelectRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestFloat64SelectRegistersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat32SelectStackParamsReturnRegTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestFloat32SelectStackParamsReturnRegTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestFloat32SelectStackParamsReturnRegTest {
    pub unsafe fn test_body(&self) {
        let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_float_code(0)];
        rt::object!(params = Allocator::construct(Ptr::null(), 0, Ptr::null(), 0));
        rt::object!(rets = Allocator::construct(Ptr::null(), 0, rarray.p().cast(), 1));
        let config = RegisterConfig::new(params, rets);
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        for count in 1..6i32 {
            let mut sig = ArgsBufferSig::<f32>::new(count);
            let desc = config.create(zone, sig.p().cast());
            run_select_0_f32(TestWithIsolate::i_isolate(self), desc);
            run_select_1_f32(TestWithIsolate::i_isolate(self), desc);
            run_select_2_f32(TestWithIsolate::i_isolate(self), desc);
            run_select_3_f32(TestWithIsolate::i_isolate(self), desc);
            run_select_4_f32(TestWithIsolate::i_isolate(self), desc);
            run_select_5_f32(TestWithIsolate::i_isolate(self), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float32_select_stack_params_return_reg_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32Select_stack_params_return_reg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1127)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1127), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestFloat32SelectStackParamsReturnRegTest>(TestFactoryImpl::<RunNativeCallsTestFloat32SelectStackParamsReturnRegTest>::new_run_native_calls_test_float32_select_stack_params_return_reg_test())).0).release().cast())
    };
}

impl RunNativeCallsTestFloat32SelectStackParamsReturnRegTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_FLOAT32_SELECT_STACK_PARAMS_RETURN_REG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestFloat32SelectStackParamsReturnRegTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64SelectStackParamsReturnRegTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestFloat64SelectStackParamsReturnRegTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestFloat64SelectStackParamsReturnRegTest {
    pub unsafe fn test_body(&self) {
        let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
        rt::object!(params = Allocator::construct(Ptr::null(), 0, Ptr::null(), 0));
        rt::object!(rets = Allocator::construct(Ptr::null(), 0, rarray.p().cast(), 1));
        let config = RegisterConfig::new(params, rets);
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        for count in 1..6i32 {
            let mut sig = ArgsBufferSig::<f64>::new(count);
            let desc = config.create(zone, sig.p().cast());
            run_select_0_f64(TestWithIsolate::i_isolate(self), desc);
            run_select_1_f64(TestWithIsolate::i_isolate(self), desc);
            run_select_2_f64(TestWithIsolate::i_isolate(self), desc);
            run_select_3_f64(TestWithIsolate::i_isolate(self), desc);
            run_select_4_f64(TestWithIsolate::i_isolate(self), desc);
            run_select_5_f64(TestWithIsolate::i_isolate(self), desc);
        }
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float64_select_stack_params_return_reg_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64Select_stack_params_return_reg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1147)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1147), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestFloat64SelectStackParamsReturnRegTest>(TestFactoryImpl::<RunNativeCallsTestFloat64SelectStackParamsReturnRegTest>::new_run_native_calls_test_float64_select_stack_params_return_reg_test())).0).release().cast())
    };
}

impl RunNativeCallsTestFloat64SelectStackParamsReturnRegTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_FLOAT64_SELECT_STACK_PARAMS_RETURN_REG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestFloat64SelectStackParamsReturnRegTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestFloat64StackParamsToStackParamsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestFloat64StackParamsToStackParamsTest, base: InternalTestWithIsolate);

impl RunNativeCallsTestFloat64StackParamsToStackParamsTest {
    pub unsafe fn test_body(&self) {
        let mut rarray: [i32; 1] = [RegisterConfiguration::default().get_allocatable_double_code(0)];
        rt::object!(params = Allocator::construct(Ptr::null(), 0, Ptr::null(), 0));
        rt::object!(rets = Allocator::construct(Ptr::null(), 0, rarray.p().cast(), 1));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        let mut sig = ArgsBufferSig::<f64>::new(2);
        let config = RegisterConfig::new(params, rets);
        let desc = config.create(zone, sig.p().cast());
        run_computation::<f64>(
            TestWithIsolate::i_isolate(self),
            desc,
            Some(build_select_with_call_plain_0),
            Some(compute_select_plain_0_f64),
            1098,
        );
        run_computation::<f64>(
            TestWithIsolate::i_isolate(self),
            desc,
            Some(build_select_with_call_plain_1),
            Some(compute_select_plain_1_f64),
            1099,
        );
    }
}

pub static RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_float64_stack_params_to_stack_params_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64StackParamsToStackParams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1168)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1168), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestFloat64StackParamsToStackParamsTest>(TestFactoryImpl::<RunNativeCallsTestFloat64StackParamsToStackParamsTest>::new_run_native_calls_test_float64_stack_params_to_stack_params_test())).0).release().cast())
    };
}

impl RunNativeCallsTestFloat64StackParamsToStackParamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_FLOAT64_STACK_PARAMS_TO_STACK_PARAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestFloat64StackParamsToStackParamsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams0Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestMixedParams0Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestMixedParams0Test {
    pub unsafe fn test_body(&self) { mixed_param_test(TestWithIsolate::i_isolate(self), 0); }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_0_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MixedParams_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1189)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1189), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1189), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestMixedParams0Test>(TestFactoryImpl::<RunNativeCallsTestMixedParams0Test>::new_run_native_calls_test_mixed_params_0_test())).0).release().cast())
    };
}

impl RunNativeCallsTestMixedParams0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_MIXED_PARAMS0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestMixedParams0TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestMixedParams1Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestMixedParams1Test {
    pub unsafe fn test_body(&self) { mixed_param_test(TestWithIsolate::i_isolate(self), 1); }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_1_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MixedParams_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1190)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1190), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1190), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestMixedParams1Test>(TestFactoryImpl::<RunNativeCallsTestMixedParams1Test>::new_run_native_calls_test_mixed_params_1_test())).0).release().cast())
    };
}

impl RunNativeCallsTestMixedParams1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_MIXED_PARAMS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestMixedParams1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestMixedParams2Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestMixedParams2Test {
    pub unsafe fn test_body(&self) { mixed_param_test(TestWithIsolate::i_isolate(self), 2); }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_2_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MixedParams_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1191)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1191), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestMixedParams2Test>(TestFactoryImpl::<RunNativeCallsTestMixedParams2Test>::new_run_native_calls_test_mixed_params_2_test())).0).release().cast())
    };
}

impl RunNativeCallsTestMixedParams2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_MIXED_PARAMS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestMixedParams2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestMixedParams3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestMixedParams3Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestMixedParams3Test {
    pub unsafe fn test_body(&self) { mixed_param_test(TestWithIsolate::i_isolate(self), 3); }
}

pub static RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_mixed_params_3_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_MIXED_PARAMS_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MixedParams_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1192)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1192), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestMixedParams3Test>(TestFactoryImpl::<RunNativeCallsTestMixedParams3Test>::new_run_native_calls_test_mixed_params_3_test())).0).release().cast())
    };
}

impl RunNativeCallsTestMixedParams3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_MIXED_PARAMS3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestMixedParams3TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotInt32Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunStackSlotInt32Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunStackSlotInt32Test {
    pub unsafe fn test_body(&self) {
        let magic: i32 = 0x12345678;
        test_stack_slot_i32(TestWithIsolate::i_isolate(self), MachineType::Int32(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_int32_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunStackSlotInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1194)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1194), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1194), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunStackSlotInt32Test>(TestFactoryImpl::<RunNativeCallsTestRunStackSlotInt32Test>::new_run_native_calls_test_run_stack_slot_int32_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunStackSlotInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunStackSlotInt32TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotInt64Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunStackSlotInt64Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunStackSlotInt64Test {
    pub unsafe fn test_body(&self) {
        let magic: isize = 0x123456789ABCDEF0;
        test_stack_slot_isize(TestWithIsolate::i_isolate(self), MachineType::Int64(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_int64_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunStackSlotInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1200)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1200), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1200), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunStackSlotInt64Test>(TestFactoryImpl::<RunNativeCallsTestRunStackSlotInt64Test>::new_run_native_calls_test_run_stack_slot_int64_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunStackSlotInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunStackSlotInt64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotFloat32Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunStackSlotFloat32Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunStackSlotFloat32Test {
    pub unsafe fn test_body(&self) {
        let magic: f32 = 1234.125;
        test_stack_slot_f32(TestWithIsolate::i_isolate(self), MachineType::Float32(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_float32_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunStackSlotFloat32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1206)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1206), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunStackSlotFloat32Test>(TestFactoryImpl::<RunNativeCallsTestRunStackSlotFloat32Test>::new_run_native_calls_test_run_stack_slot_float32_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunStackSlotFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunStackSlotFloat32TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNativeCallsTestRunStackSlotFloat64Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(RunNativeCallsTestRunStackSlotFloat64Test, base: InternalTestWithIsolate);

impl RunNativeCallsTestRunStackSlotFloat64Test {
    pub unsafe fn test_body(&self) {
        let magic: f64 = 3456.375;
        test_stack_slot_f64(TestWithIsolate::i_isolate(self), MachineType::Float64(), magic);
    }
}

pub static RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_native_calls_test_run_stack_slot_float64_test_test_info() {
    *RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunNativeCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunStackSlotFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1211)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1211), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-native-calls-unittest.cc".p(), 1211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunNativeCallsTestRunStackSlotFloat64Test>(TestFactoryImpl::<RunNativeCallsTestRunStackSlotFloat64Test>::new_run_native_calls_test_run_stack_slot_float64_test())).0).release().cast())
    };
}

impl RunNativeCallsTestRunStackSlotFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_NATIVE_CALLS_TEST_RUN_STACK_SLOT_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunNativeCallsTestRunStackSlotFloat64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
