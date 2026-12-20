// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-tail-calls-unittest.cc

use crate::lib::memory::{
    UniquePtrRunTailCallsTestCallerEvenCalleeEvenTest, UniquePtrRunTailCallsTestCallerEvenCalleeOddTest,
    UniquePtrRunTailCallsTestCallerOddCalleeEvenTest, UniquePtrRunTailCallsTestCallerOddCalleeOddTest,
    UniquePtrRunTailCallsTestFuzzStackParamCountTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorNodePtrAllocator_2;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_eq;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::SignatureBuilderLocationSignature;
use crate::src::codegen::tnode::{IntPtrT, TNode, WordT};
use crate::src::codegen::x64::register_x64::{RETURN_REGISTER0, Register};
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, js_parameter_count, kDontAdaptArgumentsSentinel};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::compiler::linkage::{
    CallDescriptor, CallDescriptorFlag, CallDescriptorKind, NO_CALLEE_SAVED, NO_CALLEE_SAVED_FP,
};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_tail_calls_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithContext,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Function that takes a number of pointer-sized integer arguments, calculates a
/// weighted sum of them and returns it.
pub unsafe fn build_callee(isolate: *mut Isolate, call_descriptor: *mut CallDescriptor) -> Handle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_call_descriptor(isolate, call_descriptor, c"callee".as_ptr())
    );
    rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
    let param_slots = CallDescriptor::parameter_slot_count(call_descriptor) as i32;
    let mut sum = CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, 0);
    for i in 0..param_slots {
        let product = TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_mul(
            assembler as *mut CodeAssembler,
            CodeAssembler::unchecked_parameter::<IntPtrT>(assembler as *mut CodeAssembler, i),
            CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, (i + 1) as isize),
        ));
        sum = CodeAssembler::signed_word_t(
            assembler as *mut CodeAssembler,
            CodeAssembler::int_ptr_add_word_t(
                assembler as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_int_ptr_t(sum),
                product,
            ),
        );
    }
    CodeAssembler::return_word_t(assembler as *mut CodeAssembler, TNode::<WordT>::from_t_node_int_ptr_t(sum));
    CodeAssemblerTester::generate_code_close_and_escape(tester)
}

/// Function that tail-calls another function with a number of pointer-sized
/// integer arguments.
pub unsafe fn build_caller(
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    callee_descriptor: *mut CallDescriptor,
) -> Handle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_call_descriptor(isolate, call_descriptor, c"caller".as_ptr())
    );
    rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
    rt::scoped!(VectorNodePtrAllocator_2, params = VectorNodePtrAllocator_2::new());
    // The first parameter is always the callee.
    let code = build_callee(isolate, callee_descriptor);
    VectorNodePtrAllocator_2::push_back_move_move(
        &raw mut params,
        CodeAssembler::heap_constant_no_hole::<Code>(assembler as *mut CodeAssembler, code).to_node_ptr(),
    );
    let param_slots = CallDescriptor::parameter_slot_count(callee_descriptor) as i32;
    for i in 0..param_slots {
        VectorNodePtrAllocator_2::push_back_move_move(
            &raw mut params,
            CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, i as isize).to_node_ptr(),
        );
    }
    RawMachineAssembler::tail_call_n(
        CodeAssemblerTester::raw_assembler_for_testing(tester),
        callee_descriptor,
        param_slots.wrapping_add(1),
        VectorNodePtrAllocator_2::data(&raw mut params),
    );
    CodeAssemblerTester::generate_code_close_and_escape(tester)
}

/// Setup function, which calls "caller".
pub unsafe fn build_setup_function(
    isolate: *mut Isolate,
    caller_descriptor: *mut CallDescriptor,
    callee_descriptor: *mut CallDescriptor,
) -> DirectHandle<Code> {
    rt::object!(
        tester = CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(0), c"test".as_ptr())
    );
    rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
    rt::scoped!(VectorNodePtrAllocator_2, params = VectorNodePtrAllocator_2::new());
    // The first parameter is always the callee.
    let code = build_caller(isolate, caller_descriptor, callee_descriptor);
    VectorNodePtrAllocator_2::push_back_move_move(
        &raw mut params,
        CodeAssembler::heap_constant_no_hole::<Code>(assembler as *mut CodeAssembler, code).to_node_ptr(),
    );
    // Set up arguments for "Caller".
    let param_slots = CallDescriptor::parameter_slot_count(caller_descriptor) as i32;
    for i in 0..param_slots {
        // Use values that are different from the ones we will pass to this
        // function's callee later.
        VectorNodePtrAllocator_2::push_back_move_move(
            &raw mut params,
            CodeAssembler::int_ptr_constant(assembler as *mut CodeAssembler, i.wrapping_add(42) as isize).to_node_ptr(),
        );
    }
    let intptr_result = CodeAssembler::unchecked_cast::<IntPtrT>(
        assembler as *mut CodeAssembler,
        RawMachineAssembler::call_n(
            CodeAssemblerTester::raw_assembler_for_testing(tester),
            caller_descriptor,
            param_slots.wrapping_add(1),
            VectorNodePtrAllocator_2::data(&raw mut params),
        ),
    );
    CodeAssembler::return_(
        assembler as *mut CodeAssembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(assembler, intptr_result)),
    );
    DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(tester))
}

pub unsafe fn create_descriptor_for_stack_arguments(zone: *mut Zone, param_slots: i32) -> *mut CallDescriptor {
    let mut locations = SignatureBuilderLocationSignature::new(zone, 1, param_slots as usize);
    SignatureBuilderLocationSignature::add_return_location_signature(
        &raw mut locations,
        LinkageLocation::for_register(RETURN_REGISTER0.base.code() as i32, MachineType::IntPtr()),
    );
    for i in 0..param_slots {
        SignatureBuilderLocationSignature::add_param_location_signature(
            &raw mut locations,
            LinkageLocation::for_caller_frame_slot(i - param_slots, MachineType::IntPtr()),
        );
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
    Zone::make_call_descriptor_2(
        zone,
        CallDescriptorKind::CallCodeObject,
        CODE_ENTRYPOINT_TAG_FOR_TESTING,
        MachineType::AnyTagged(),
        LinkageLocation::for_any_register(MachineType::AnyTagged()),
        SignatureBuilderLocationSignature::get(&raw const locations),
        param_slots as usize,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        NO_CALLEE_SAVED,
        NO_CALLEE_SAVED_FP,
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
        rt::EMPTY.as_ptr(),
        RegListBase::<Register>::new(),
        0,
        INVALID_WASM_SIGNATURE_HASH,
        kDontAdaptArgumentsSentinel,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest {
    pub base: WithZoneMixinTestWithContext,
}

impl RunTailCallsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithContext::construct(this as *mut WithZoneMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const RUN_TAIL_CALLS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithContext::destroy(this as *mut WithZoneMixinTestWithContext);
    }

    /// Test a tail call from a caller with n parameters to a callee with m
    /// parameters. All parameters are pointer-sized.
    #[inline]
    pub unsafe fn test_helper(this: *mut Self, n: i32, m: i32) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let caller_descriptor = create_descriptor_for_stack_arguments(
            WithZoneMixinTestWithContext::zone(this as *mut WithZoneMixinTestWithContext),
            n,
        );
        let callee_descriptor = create_descriptor_for_stack_arguments(
            WithZoneMixinTestWithContext::zone(this as *mut WithZoneMixinTestWithContext),
            m,
        );
        let setup = build_setup_function(isolate, caller_descriptor, callee_descriptor);
        rt::local!(ft = FunctionTester::construct_with_code(isolate, setup, 0));
        let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
        let mut expected: i32 = 0;
        for i in 0..m {
            expected = expected.wrapping_add((i + 1).wrapping_mul(i));
        }
        check_eq!(
            expected,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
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
        type_info: std::ptr::null(),
        slots: RunTailCallsTestVtable {
            destroy: RunTailCallsTest::destroy,
            delete: |p0| unsafe {
                RunTailCallsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerOddCalleeEvenTest {
    pub base: RunTailCallsTest,
}

impl RunTailCallsTestCallerOddCalleeEvenTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 1, 0);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 1, 2);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 3, 2);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 3, 4);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunTailCallsTestCallerOddCalleeEvenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallerOddCalleeEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_type_id_run_tail_calls_test(),
            SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrRunTailCallsTestCallerOddCalleeEvenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunTailCallsTestCallerOddCalleeEvenTest>>(TestFactoryImplVtable::<RunTailCallsTestCallerOddCalleeEvenTest>::new_run_tail_calls_test_caller_odd_callee_even_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunTailCallsTestCallerOddCalleeEvenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunTailCallsTest::construct(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_EVEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunTailCallsTest::destroy(this as *mut RunTailCallsTest); }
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
    type_info: std::ptr::null(),
    slots: RunTailCallsTestCallerOddCalleeEvenTestVtable {
        destroy: RunTailCallsTestCallerOddCalleeEvenTest::destroy,
        delete: |p0| unsafe {
            RunTailCallsTestCallerOddCalleeEvenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunTailCallsTestCallerOddCalleeEvenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerOddCalleeOddTest {
    pub base: RunTailCallsTest,
}

impl RunTailCallsTestCallerOddCalleeOddTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 1, 1);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 1, 3);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 3, 1);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 3, 3);
    }
}

pub static RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_caller_odd_callee_odd_test_test_info() {
    *RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunTailCallsTestCallerOddCalleeOddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallerOddCalleeOdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_run_tail_calls_test(),
            SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrRunTailCallsTestCallerOddCalleeOddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunTailCallsTestCallerOddCalleeOddTest>>(TestFactoryImplVtable::<RunTailCallsTestCallerOddCalleeOddTest>::new_run_tail_calls_test_caller_odd_callee_odd_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunTailCallsTestCallerOddCalleeOddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunTailCallsTest::construct(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_TAIL_CALLS_TEST_CALLER_ODD_CALLEE_ODD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunTailCallsTest::destroy(this as *mut RunTailCallsTest); }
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
    type_info: std::ptr::null(),
    slots: RunTailCallsTestCallerOddCalleeOddTestVtable {
        destroy: RunTailCallsTestCallerOddCalleeOddTest::destroy,
        delete: |p0| unsafe {
            RunTailCallsTestCallerOddCalleeOddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunTailCallsTestCallerOddCalleeOddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerEvenCalleeEvenTest {
    pub base: RunTailCallsTest,
}

impl RunTailCallsTestCallerEvenCalleeEvenTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 0, 0);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 0, 2);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 2, 0);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 2, 2);
    }
}

pub static RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_caller_even_callee_even_test_test_info() {
    *RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunTailCallsTestCallerEvenCalleeEvenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallerEvenCalleeEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            get_type_id_run_tail_calls_test(),
            SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrRunTailCallsTestCallerEvenCalleeEvenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunTailCallsTestCallerEvenCalleeEvenTest>>(TestFactoryImplVtable::<RunTailCallsTestCallerEvenCalleeEvenTest>::new_run_tail_calls_test_caller_even_callee_even_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunTailCallsTestCallerEvenCalleeEvenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunTailCallsTest::construct(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_EVEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunTailCallsTest::destroy(this as *mut RunTailCallsTest); }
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
    type_info: std::ptr::null(),
    slots: RunTailCallsTestCallerEvenCalleeEvenTestVtable {
        destroy: RunTailCallsTestCallerEvenCalleeEvenTest::destroy,
        delete: |p0| unsafe {
            RunTailCallsTestCallerEvenCalleeEvenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunTailCallsTestCallerEvenCalleeEvenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestCallerEvenCalleeOddTest {
    pub base: RunTailCallsTest,
}

impl RunTailCallsTestCallerEvenCalleeOddTest {
    pub unsafe fn test_body(this: *mut Self) {
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 0, 1);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 0, 3);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 2, 1);
        RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, 2, 3);
    }
}

pub static RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_caller_even_callee_odd_test_test_info() {
    *RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunTailCallsTestCallerEvenCalleeOddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallerEvenCalleeOdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_run_tail_calls_test(),
            SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrRunTailCallsTestCallerEvenCalleeOddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunTailCallsTestCallerEvenCalleeOddTest>>(TestFactoryImplVtable::<RunTailCallsTestCallerEvenCalleeOddTest>::new_run_tail_calls_test_caller_even_callee_odd_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunTailCallsTestCallerEvenCalleeOddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunTailCallsTest::construct(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_TAIL_CALLS_TEST_CALLER_EVEN_CALLEE_ODD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunTailCallsTest::destroy(this as *mut RunTailCallsTest); }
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
    type_info: std::ptr::null(),
    slots: RunTailCallsTestCallerEvenCalleeOddTestVtable {
        destroy: RunTailCallsTestCallerEvenCalleeOddTest::destroy,
        delete: |p0| unsafe {
            RunTailCallsTestCallerEvenCalleeOddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunTailCallsTestCallerEvenCalleeOddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTestFuzzStackParamCountTest {
    pub base: RunTailCallsTest,
}

impl RunTailCallsTestFuzzStackParamCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        let num_tests: i32 = 20;
        let max_slots: i32 = 30;
        let rng = Isolate::random_number_generator(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        for _ in 0..num_tests {
            let n = RandomNumberGenerator::next_int_with_max(rng, max_slots);
            let m = RandomNumberGenerator::next_int_with_max(rng, max_slots);
            RunTailCallsTest::test_helper(this as *mut RunTailCallsTest, n, m);
        }
    }
}

pub static RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_tail_calls_test_fuzz_stack_param_count_test_test_info() {
    *RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunTailCallsTestFuzzStackParamCountTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzStackParamCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_run_tail_calls_test(),
            SuiteApiResolver::<RunTailCallsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<RunTailCallsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrRunTailCallsTestFuzzStackParamCountTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunTailCallsTestFuzzStackParamCountTest>>(TestFactoryImplVtable::<RunTailCallsTestFuzzStackParamCountTest>::new_run_tail_calls_test_fuzz_stack_param_count_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunTailCallsTestFuzzStackParamCountTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunTailCallsTest::construct(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_TAIL_CALLS_TEST_FUZZ_STACK_PARAM_COUNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunTailCallsTest::destroy(this as *mut RunTailCallsTest); }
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
    type_info: std::ptr::null(),
    slots: RunTailCallsTestFuzzStackParamCountTestVtable {
        destroy: RunTailCallsTestFuzzStackParamCountTest::destroy,
        delete: |p0| unsafe {
            RunTailCallsTestFuzzStackParamCountTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunTailCallsTestFuzzStackParamCountTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
