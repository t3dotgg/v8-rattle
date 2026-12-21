// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-tail-calls-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRunTailCallsTestCallerEvenCalleeEvenTest, UniquePtrRunTailCallsTestCallerEvenCalleeOddTest,
    UniquePtrRunTailCallsTestCallerOddCalleeEvenTest, UniquePtrRunTailCallsTestCallerOddCalleeOddTest,
    UniquePtrRunTailCallsTestFuzzStackParamCountTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_eq;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{LocationSignature, SignatureBuilder};
use crate::src::codegen::tnode::{IntPtrT, TNode, WordT};
use crate::src::codegen::x64::register_x64::RETURN_REGISTER0;
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, js_parameter_count, kDontAdaptArgumentsSentinel};
use crate::src::compiler::linkage::{
    CallDescriptor, CallDescriptorFlag, CallDescriptorKind, NO_CALLEE_SAVED, NO_CALLEE_SAVED_FP,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_tail_calls_test;
use crate::test_::unittests::test_utils::{TestWithContextAndZone, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Function that takes a number of pointer-sized integer arguments, calculates a
/// weighted sum of them and returns it.
pub unsafe fn build_callee(isolate: Ptr<Isolate>, call_descriptor: Ptr<CallDescriptor>) -> Handle_2<Code> {
    rt::object!(tester = CodeAssemblerTester::construct_with_call_descriptor(isolate, call_descriptor, c"callee".p()));
    rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
    let param_slots = call_descriptor.parameter_slot_count() as i32;
    let mut sum = assembler.int_ptr_constant(0);
    for i in 0..param_slots {
        let product = TNode::<WordT>::from_t_node_int_ptr_t(
            assembler
                .int_ptr_mul(assembler.unchecked_parameter::<IntPtrT>(i), assembler.int_ptr_constant((i + 1) as isize)),
        );
        sum = assembler.signed_word_t(assembler.int_ptr_add_word_t(TNode::from_t_node_int_ptr_t(sum), product));
    }
    assembler.return_word_t(TNode::from_t_node_int_ptr_t(sum));
    tester.generate_code_close_and_escape()
}

/// Function that tail-calls another function with a number of pointer-sized
/// integer arguments.
pub unsafe fn build_caller(
    isolate: Ptr<Isolate>,
    call_descriptor: Ptr<CallDescriptor>,
    callee_descriptor: Ptr<CallDescriptor>,
) -> Handle_2<Code> {
    rt::object!(tester = CodeAssemblerTester::construct_with_call_descriptor(isolate, call_descriptor, c"caller".p()));
    rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, params = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    // The first parameter is always the callee.
    let code = build_callee(isolate, callee_descriptor);
    params.push_back_move(assembler.heap_constant_no_hole::<Code, Handle_2<Code>>(code).to_node_ptr());
    let param_slots = callee_descriptor.parameter_slot_count() as i32;
    for i in 0..param_slots {
        params.push_back_move(assembler.int_ptr_constant(i as isize).to_node_ptr());
    }
    // DCHECK_EQ(param_slots + 1, params.size());
    tester.raw_assembler_for_testing().tail_call_n(callee_descriptor, param_slots.wrapping_add(1), params.data_mut());
    tester.generate_code_close_and_escape()
}

/// Setup function, which calls "caller".
pub unsafe fn build_setup_function(
    isolate: Ptr<Isolate>,
    caller_descriptor: Ptr<CallDescriptor>,
    callee_descriptor: Ptr<CallDescriptor>,
) -> DirectHandle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(0), c"test".p())
    );
    rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, params = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    // The first parameter is always the callee.
    let code = build_caller(isolate, caller_descriptor, callee_descriptor);
    params.push_back_move(assembler.heap_constant_no_hole::<Code, Handle_2<Code>>(code).to_node_ptr());
    // Set up arguments for "Caller".
    let param_slots = caller_descriptor.parameter_slot_count() as i32;
    for i in 0..param_slots {
        // Use values that are different from the ones we will pass to this
        // function's callee later.
        params.push_back_move(assembler.int_ptr_constant(i.wrapping_add(42) as isize).to_node_ptr());
    }
    // DCHECK_EQ(param_slots + 1, params.size());
    let intptr_result = assembler.unchecked_cast::<IntPtrT>(tester.raw_assembler_for_testing().call_n(
        caller_descriptor,
        param_slots.wrapping_add(1),
        params.data_mut(),
    ));
    assembler.return_(TNode::from_t_node_smi(assembler.smi_tag(intptr_result)));
    DirectHandle::from_handle(tester.generate_code_close_and_escape())
}

pub unsafe fn create_descriptor_for_stack_arguments(zone: Ptr<Zone>, param_slots: i32) -> Ptr<CallDescriptor> {
    let locations = SignatureBuilder::<LocationSignature, LinkageLocation>::new(zone, 1, param_slots as usize);
    locations.add_return_location_signature(LinkageLocation::for_register(
        RETURN_REGISTER0.code() as i32,
        MachineType::IntPtr(),
    ));
    for i in 0..param_slots {
        locations.add_param_location_signature(LinkageLocation::for_caller_frame_slot(
            i - param_slots,
            MachineType::IntPtr(),
        ));
    }
    // kind
    // tag
    // target MachineType
    // target location
    // location_sig
    // stack parameter slots
    // callee-saved registers
    // callee-saved fp
    // flags
    zone.make_call_descriptor(
        CallDescriptorKind::CallCodeObject,
        CODE_ENTRYPOINT_TAG_FOR_TESTING,
        MachineType::AnyTagged(),
        LinkageLocation::for_any_register(MachineType::AnyTagged()),
        locations.get(),
        param_slots as usize,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        NO_CALLEE_SAVED,
        NO_CALLEE_SAVED_FP,
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
        Ptr::new(rt::EMPTY.as_ptr()),
        RegListBase::new(),
        0,
        INVALID_WASM_SIGNATURE_HASH,
        kDontAdaptArgumentsSentinel,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest {
    pub base: TestWithContextAndZone,
}

rt::derives!(RunTailCallsTest, base: TestWithContextAndZone);

impl RunTailCallsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_TAIL_CALLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContextAndZone::destroy(self); }

    /// Test a tail call from a caller with n parameters to a callee with m
    /// parameters. All parameters are pointer-sized.
    #[inline]
    pub unsafe fn test_helper(&self, n: i32, m: i32) {
        let isolate = TestWithIsolate::i_isolate(self);
        let caller_descriptor = create_descriptor_for_stack_arguments(self.zone(), n);
        let callee_descriptor = create_descriptor_for_stack_arguments(self.zone(), m);
        let setup = build_setup_function(isolate, caller_descriptor, callee_descriptor);
        rt::local!(ft = FunctionTester::construct_with_code(isolate, setup, 0));
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
        let mut expected: i32 = 0;
        for i in 0..m {
            expected = expected.wrapping_add((i + 1).wrapping_mul(i));
        }
        check_eq!(
            expected,
            cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(),
            c"expected == Cast<Smi>(*result).value()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestVtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest),
    pub delete: unsafe fn(*mut RunTailCallsTest),
    pub set_up: unsafe fn(*mut RunTailCallsTest),
    pub tear_down: unsafe fn(*mut RunTailCallsTest),
    pub test_body: unsafe fn(*mut RunTailCallsTest),
    pub setup: unsafe fn(*mut RunTailCallsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_TAIL_CALLS_TEST_VTABLE: rt::Const<(rt::VTable<RunTailCallsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunTailCallsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerOddCalleeEvenTest {
    pub base: RunTailCallsTest,
}

rt::derives!(RunTailCallsTestCallerOddCalleeEvenTest, base: RunTailCallsTest);

impl RunTailCallsTestCallerOddCalleeEvenTest {
    pub unsafe fn test_body(&self) {
        self.test_helper(1, 0);
        self.test_helper(1, 2);
        self.test_helper(3, 2);
        self.test_helper(3, 4);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunTailCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallerOddCalleeEven".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 134)).0), get_type_id_run_tail_calls_test(), SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 134), SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunTailCallsTestCallerOddCalleeEvenTest>(TestFactoryImpl::<RunTailCallsTestCallerOddCalleeEvenTest>::new_run_tail_calls_test_caller_odd_callee_even_test())).0).release().cast())
    };
}

impl RunTailCallsTestCallerOddCalleeEvenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunTailCallsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_EVEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunTailCallsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerOddCalleeEvenTestVtable {
    pub destroy: unsafe fn(*mut RunTailCallsTestCallerOddCalleeEvenTest),
    pub delete: unsafe fn(*mut RunTailCallsTestCallerOddCalleeEvenTest),
    pub set_up: unsafe fn(*mut RunTailCallsTestCallerOddCalleeEvenTest),
    pub tear_down: unsafe fn(*mut RunTailCallsTestCallerOddCalleeEvenTest),
    pub test_body: unsafe fn(*mut RunTailCallsTestCallerOddCalleeEvenTest),
    pub setup: unsafe fn(*mut RunTailCallsTestCallerOddCalleeEvenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_EVEN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTestCallerOddCalleeEvenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunTailCallsTestCallerOddCalleeEvenTestVtable {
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
pub struct RunTailCallsTestCallerOddCalleeOddTest {
    pub base: RunTailCallsTest,
}

rt::derives!(RunTailCallsTestCallerOddCalleeOddTest, base: RunTailCallsTest);

impl RunTailCallsTestCallerOddCalleeOddTest {
    pub unsafe fn test_body(&self) {
        self.test_helper(1, 1);
        self.test_helper(1, 3);
        self.test_helper(3, 1);
        self.test_helper(3, 3);
    }
}

pub static RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_caller_odd_callee_odd_test_test_info() {
    *RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunTailCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallerOddCalleeOdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_run_tail_calls_test(), SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 141), SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunTailCallsTestCallerOddCalleeOddTest>(TestFactoryImpl::<RunTailCallsTestCallerOddCalleeOddTest>::new_run_tail_calls_test_caller_odd_callee_odd_test())).0).release().cast())
    };
}

impl RunTailCallsTestCallerOddCalleeOddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunTailCallsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunTailCallsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerOddCalleeOddTestVtable {
    pub destroy: unsafe fn(*mut RunTailCallsTestCallerOddCalleeOddTest),
    pub delete: unsafe fn(*mut RunTailCallsTestCallerOddCalleeOddTest),
    pub set_up: unsafe fn(*mut RunTailCallsTestCallerOddCalleeOddTest),
    pub tear_down: unsafe fn(*mut RunTailCallsTestCallerOddCalleeOddTest),
    pub test_body: unsafe fn(*mut RunTailCallsTestCallerOddCalleeOddTest),
    pub setup: unsafe fn(*mut RunTailCallsTestCallerOddCalleeOddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTestCallerOddCalleeOddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunTailCallsTestCallerOddCalleeOddTestVtable {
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
pub struct RunTailCallsTestCallerEvenCalleeEvenTest {
    pub base: RunTailCallsTest,
}

rt::derives!(RunTailCallsTestCallerEvenCalleeEvenTest, base: RunTailCallsTest);

impl RunTailCallsTestCallerEvenCalleeEvenTest {
    pub unsafe fn test_body(&self) {
        self.test_helper(0, 0);
        self.test_helper(0, 2);
        self.test_helper(2, 0);
        self.test_helper(2, 2);
    }
}

pub static RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_caller_even_callee_even_test_test_info() {
    *RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunTailCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallerEvenCalleeEven".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 148)).0), get_type_id_run_tail_calls_test(), SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 148), SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunTailCallsTestCallerEvenCalleeEvenTest>(TestFactoryImpl::<RunTailCallsTestCallerEvenCalleeEvenTest>::new_run_tail_calls_test_caller_even_callee_even_test())).0).release().cast())
    };
}

impl RunTailCallsTestCallerEvenCalleeEvenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunTailCallsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunTailCallsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerEvenCalleeEvenTestVtable {
    pub destroy: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeEvenTest),
    pub delete: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeEvenTest),
    pub set_up: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeEvenTest),
    pub tear_down: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeEvenTest),
    pub test_body: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeEvenTest),
    pub setup: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeEvenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTestCallerEvenCalleeEvenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunTailCallsTestCallerEvenCalleeEvenTestVtable {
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
pub struct RunTailCallsTestCallerEvenCalleeOddTest {
    pub base: RunTailCallsTest,
}

rt::derives!(RunTailCallsTestCallerEvenCalleeOddTest, base: RunTailCallsTest);

impl RunTailCallsTestCallerEvenCalleeOddTest {
    pub unsafe fn test_body(&self) {
        self.test_helper(0, 1);
        self.test_helper(0, 3);
        self.test_helper(2, 1);
        self.test_helper(2, 3);
    }
}

pub static RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_caller_even_callee_odd_test_test_info() {
    *RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunTailCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallerEvenCalleeOdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_run_tail_calls_test(), SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 155), SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunTailCallsTestCallerEvenCalleeOddTest>(TestFactoryImpl::<RunTailCallsTestCallerEvenCalleeOddTest>::new_run_tail_calls_test_caller_even_callee_odd_test())).0).release().cast())
    };
}

impl RunTailCallsTestCallerEvenCalleeOddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunTailCallsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunTailCallsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerEvenCalleeOddTestVtable {
    pub destroy: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeOddTest),
    pub delete: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeOddTest),
    pub set_up: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeOddTest),
    pub tear_down: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeOddTest),
    pub test_body: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeOddTest),
    pub setup: unsafe fn(*mut RunTailCallsTestCallerEvenCalleeOddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTestCallerEvenCalleeOddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunTailCallsTestCallerEvenCalleeOddTestVtable {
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
pub struct RunTailCallsTestFuzzStackParamCountTest {
    pub base: RunTailCallsTest,
}

rt::derives!(RunTailCallsTestFuzzStackParamCountTest, base: RunTailCallsTest);

impl RunTailCallsTestFuzzStackParamCountTest {
    pub unsafe fn test_body(&self) {
        let num_tests: i32 = 20;
        let max_slots: i32 = 30;
        let rng = TestWithIsolate::i_isolate(self).random_number_generator();
        for _ in 0..num_tests {
            let n = rng.next_int_with_max(max_slots);
            let m = rng.next_int_with_max(max_slots);
            self.test_helper(n, m);
        }
    }
}

pub static RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_fuzz_stack_param_count_test_test_info() {
    *RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunTailCallsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzStackParamCount".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 162)).0), get_type_id_run_tail_calls_test(), SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 162), SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-tail-calls-unittest.cc".p(), 162), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunTailCallsTestFuzzStackParamCountTest>(TestFactoryImpl::<RunTailCallsTestFuzzStackParamCountTest>::new_run_tail_calls_test_fuzz_stack_param_count_test())).0).release().cast())
    };
}

impl RunTailCallsTestFuzzStackParamCountTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunTailCallsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunTailCallsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestFuzzStackParamCountTestVtable {
    pub destroy: unsafe fn(*mut RunTailCallsTestFuzzStackParamCountTest),
    pub delete: unsafe fn(*mut RunTailCallsTestFuzzStackParamCountTest),
    pub set_up: unsafe fn(*mut RunTailCallsTestFuzzStackParamCountTest),
    pub tear_down: unsafe fn(*mut RunTailCallsTestFuzzStackParamCountTest),
    pub test_body: unsafe fn(*mut RunTailCallsTestFuzzStackParamCountTest),
    pub setup: unsafe fn(*mut RunTailCallsTestFuzzStackParamCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTestFuzzStackParamCountTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunTailCallsTestFuzzStackParamCountTestVtable {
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
