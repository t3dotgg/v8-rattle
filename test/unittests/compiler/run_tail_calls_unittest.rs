// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-tail-calls-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0488, unique_ptr_2163, unique_ptr_65ab, unique_ptr_6e7a, unique_ptr_f862,
};
use crate::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::lib::string::basic_string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::SignatureBuilder_8166;
use crate::src::codegen::tnode::{IntPtrT, TNode, WordT};
use crate::src::codegen::x64::register_x64::{Register, kReturnRegister0};
use crate::src::common::globals::{JSParameterCount, kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::compiler::linkage::{CallDescriptor, kNoCalleeSaved, kNoCalleeSavedFp};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::code_entrypoint_tag::kCodeEntrypointTagForTesting;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RunTailCallsTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// Function that takes a number of pointer-sized integer arguments, calculates a
/// weighted sum of them and returns it.
pub unsafe fn BuildCallee(isolate: *mut Isolate, call_descriptor: *mut CallDescriptor) -> Handle<Code> {
    rt::local!(tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallDescriptor_ptr(tester, isolate, call_descriptor, c"callee".as_ptr());
    let _tester = rt::guard(tester);
    rt::local!(assembler, CodeStubAssembler);
    CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
    let _assembler = rt::guard(assembler);
    let param_slots = CallDescriptor::ParameterSlotCount(call_descriptor) as i32;
    let mut sum = CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, 0);
    for i in 0..param_slots {
        let product = TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrMul_TNode_IntPtrT(
            assembler as *mut CodeAssembler,
            CodeAssembler::UncheckedParameter::<IntPtrT>(assembler as *mut CodeAssembler, i),
            CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, i.wrapping_add(1) as isize),
        ));
        sum = CodeAssembler::Signed(
            assembler as *mut CodeAssembler,
            CodeAssembler::IntPtrAdd(assembler as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(sum), product),
        );
    }
    CodeAssembler::Return(assembler as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(sum));
    CodeAssemblerTester::GenerateCodeCloseAndEscape(tester)
}

/// Function that tail-calls another function with a number of pointer-sized
/// integer arguments.
pub unsafe fn BuildCaller(
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    callee_descriptor: *mut CallDescriptor,
) -> Handle<Code> {
    rt::local!(tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_CallDescriptor_ptr(tester, isolate, call_descriptor, c"caller".as_ptr());
    let _tester = rt::guard(tester);
    rt::local!(assembler, CodeStubAssembler);
    CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
    let _assembler = rt::guard(assembler);
    let mut params = __Cr_vector_Node_ptr_6063a::new();
    let _params = rt::guard(&raw mut params);
    // The first parameter is always the callee.
    let code = BuildCallee(isolate, callee_descriptor);
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
        &raw mut params,
        CodeAssembler::HeapConstantNoHole::<Code>(assembler as *mut CodeAssembler, code).to_Node_ptr(),
    );
    let param_slots = CallDescriptor::ParameterSlotCount(callee_descriptor) as i32;
    for i in 0..param_slots {
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
            &raw mut params,
            CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, i as isize).to_Node_ptr(),
        );
    }
    RawMachineAssembler::TailCallN(
        CodeAssemblerTester::raw_assembler_for_testing(tester),
        callee_descriptor,
        param_slots.wrapping_add(1),
        __Cr_vector_Node_ptr_6063a::data(&raw mut params),
    );
    CodeAssemblerTester::GenerateCodeCloseAndEscape(tester)
}

/// Setup function, which calls "caller".
pub unsafe fn BuildSetupFunction(
    isolate: *mut Isolate,
    caller_descriptor: *mut CallDescriptor,
    callee_descriptor: *mut CallDescriptor,
) -> DirectHandle<Code> {
    rt::local!(tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(tester, isolate, JSParameterCount(0), c"test".as_ptr());
    let _tester = rt::guard(tester);
    rt::local!(assembler, CodeStubAssembler);
    CodeStubAssembler::ctor(assembler, CodeAssemblerTester::state(tester));
    let _assembler = rt::guard(assembler);
    let mut params = __Cr_vector_Node_ptr_6063a::new();
    let _params = rt::guard(&raw mut params);
    // The first parameter is always the callee.
    let code = BuildCaller(isolate, caller_descriptor, callee_descriptor);
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
        &raw mut params,
        CodeAssembler::HeapConstantNoHole::<Code>(assembler as *mut CodeAssembler, code).to_Node_ptr(),
    );
    // Set up arguments for "Caller".
    let param_slots = CallDescriptor::ParameterSlotCount(caller_descriptor) as i32;
    for i in 0..param_slots {
        // Use values that are different from the ones we will pass to this
        // function's callee later.
        __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
            &raw mut params,
            CodeAssembler::IntPtrConstant(assembler as *mut CodeAssembler, i.wrapping_add(42) as isize).to_Node_ptr(),
        );
    }
    let intptr_result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
        assembler as *mut CodeAssembler,
        RawMachineAssembler::CallN(
            CodeAssemblerTester::raw_assembler_for_testing(tester),
            caller_descriptor,
            param_slots.wrapping_add(1),
            __Cr_vector_Node_ptr_6063a::data(&raw mut params),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        assembler as *mut CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(assembler, intptr_result)),
    );
    DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(tester))
}

pub unsafe fn CreateDescriptorForStackArguments(zone: *mut Zone, param_slots: i32) -> *mut CallDescriptor {
    let mut locations = SignatureBuilder_8166::new(zone, 1, param_slots as usize);
    SignatureBuilder_8166::AddReturn_LinkageLocation(
        &raw mut locations,
        LinkageLocation::ForRegister(kReturnRegister0.base.code() as i32, MachineType::IntPtr()),
    );
    for i in 0..param_slots {
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            LinkageLocation::ForCallerFrameSlot(i.wrapping_sub(param_slots), MachineType::IntPtr()),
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
    Zone::New_CallDescriptor(
        zone,
        CallDescriptor::kCallCodeObject,
        kCodeEntrypointTagForTesting,
        MachineType::AnyTagged(),
        LinkageLocation::ForAnyRegister(MachineType::AnyTagged()),
        SignatureBuilder_8166::Get(&raw const locations),
        param_slots as usize,
        <Flags<u8>>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
        kNoCalleeSaved,
        kNoCalleeSavedFp,
        <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
        rt::EMPTY.as_ptr(),
        RegListBase::<Register>::new(),
        0,
        kInvalidWasmSignatureHash,
        kDontAdaptArgumentsSentinel,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest {
    pub base: WithZoneMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_vtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest),
    pub delete: unsafe fn(*mut RunTailCallsTest),
    pub SetUp: unsafe fn(*mut RunTailCallsTest),
    pub TearDown: unsafe fn(*mut RunTailCallsTest),
    pub TestBody: unsafe fn(*mut RunTailCallsTest),
    pub Setup: unsafe fn(*mut RunTailCallsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunTailCallsTest_VTABLE: rt::Const<(rt::VTable<RunTailCallsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunTailCallsTest_vtable {
        destroy: RunTailCallsTest::dtor,
        delete: |p0| unsafe {
            RunTailCallsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunTailCallsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_b9332(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const RunTailCallsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_1aaf9(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        );
    }

    /// Test a tail call from a caller with n parameters to a callee with m
    /// parameters. All parameters are pointer-sized.
    #[inline]
    pub unsafe fn TestHelper(this: *mut Self, n: i32, m: i32) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let caller_descriptor = CreateDescriptorForStackArguments(
            WithZoneMixin::<WithContextMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
            ),
            n,
        );
        let callee_descriptor = CreateDescriptorForStackArguments(
            WithZoneMixin::<WithContextMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
            ),
            m,
        );
        let setup = BuildSetupFunction(isolate, caller_descriptor, callee_descriptor);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(ft, isolate, setup, 0);
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
        let mut expected: i32 = 0;
        for i in 0..m {
            expected = expected.wrapping_add(i.wrapping_add(1).wrapping_mul(i));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected,
            Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == Cast<Smi>(*result).value()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerOddCalleeEven_Test {
    pub base: RunTailCallsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerOddCalleeEven_Test_vtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeEven_Test),
    pub delete: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeEven_Test),
    pub SetUp: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeEven_Test),
    pub TearDown: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeEven_Test),
    pub TestBody: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeEven_Test),
    pub Setup: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeEven_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunTailCallsTest_CallerOddCalleeEven_Test_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTest_CallerOddCalleeEven_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunTailCallsTest_CallerOddCalleeEven_Test_vtable {
        destroy: RunTailCallsTest_CallerOddCalleeEven_Test::dtor,
        delete: |p0| unsafe {
            RunTailCallsTest_CallerOddCalleeEven_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunTailCallsTest_CallerOddCalleeEven_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunTailCallsTest_CallerOddCalleeEven_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunTailCallsTest::ctor(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RunTailCallsTest_CallerOddCalleeEven_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 1, 0);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 1, 2);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 3, 2);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 3, 4);
    }
}

pub static RunTailCallsTest_CallerOddCalleeEven_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunTailCallsTest_CallerOddCalleeEven_Test_test_info_() {
    *RunTailCallsTest_CallerOddCalleeEven_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2163);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CallerOddCalleeEven".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_RunTailCallsTest(),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    134,
                ),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    134,
                ),
                unique_ptr_2163::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunTailCallsTest_CallerOddCalleeEven_Test>>(
                        TestFactoryImpl::<RunTailCallsTest_CallerOddCalleeEven_Test>::internal_new_0d07d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunTailCallsTest_CallerOddCalleeEven_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunTailCallsTest::dtor(this as *mut RunTailCallsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerOddCalleeOdd_Test {
    pub base: RunTailCallsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerOddCalleeOdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeOdd_Test),
    pub delete: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeOdd_Test),
    pub SetUp: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeOdd_Test),
    pub TearDown: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeOdd_Test),
    pub TestBody: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeOdd_Test),
    pub Setup: unsafe fn(*mut RunTailCallsTest_CallerOddCalleeOdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunTailCallsTest_CallerOddCalleeOdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTest_CallerOddCalleeOdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunTailCallsTest_CallerOddCalleeOdd_Test_vtable {
        destroy: RunTailCallsTest_CallerOddCalleeOdd_Test::dtor,
        delete: |p0| unsafe {
            RunTailCallsTest_CallerOddCalleeOdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunTailCallsTest_CallerOddCalleeOdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunTailCallsTest_CallerOddCalleeOdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunTailCallsTest::ctor(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RunTailCallsTest_CallerOddCalleeOdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 1, 1);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 1, 3);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 3, 1);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 3, 3);
    }
}

pub static RunTailCallsTest_CallerOddCalleeOdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunTailCallsTest_CallerOddCalleeOdd_Test_test_info_() {
    *RunTailCallsTest_CallerOddCalleeOdd_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_65ab);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CallerOddCalleeOdd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_RunTailCallsTest(),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    141,
                ),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    141,
                ),
                unique_ptr_65ab::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunTailCallsTest_CallerOddCalleeOdd_Test>>(
                        TestFactoryImpl::<RunTailCallsTest_CallerOddCalleeOdd_Test>::internal_new_c03c5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunTailCallsTest_CallerOddCalleeOdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunTailCallsTest::dtor(this as *mut RunTailCallsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerEvenCalleeEven_Test {
    pub base: RunTailCallsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerEvenCalleeEven_Test_vtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeEven_Test),
    pub delete: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeEven_Test),
    pub SetUp: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeEven_Test),
    pub TearDown: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeEven_Test),
    pub TestBody: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeEven_Test),
    pub Setup: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeEven_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunTailCallsTest_CallerEvenCalleeEven_Test_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTest_CallerEvenCalleeEven_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunTailCallsTest_CallerEvenCalleeEven_Test_vtable {
        destroy: RunTailCallsTest_CallerEvenCalleeEven_Test::dtor,
        delete: |p0| unsafe {
            RunTailCallsTest_CallerEvenCalleeEven_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunTailCallsTest_CallerEvenCalleeEven_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunTailCallsTest_CallerEvenCalleeEven_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunTailCallsTest::ctor(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RunTailCallsTest_CallerEvenCalleeEven_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 0, 0);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 0, 2);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 2, 0);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 2, 2);
    }
}

pub static RunTailCallsTest_CallerEvenCalleeEven_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunTailCallsTest_CallerEvenCalleeEven_Test_test_info_() {
    *RunTailCallsTest_CallerEvenCalleeEven_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0488);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallerEvenCalleeEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RunTailCallsTest(),
            SuiteApiResolver::<RunTailCallsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<RunTailCallsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_0488::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunTailCallsTest_CallerEvenCalleeEven_Test>>(
                    TestFactoryImpl::<RunTailCallsTest_CallerEvenCalleeEven_Test>::internal_new_4ca2f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunTailCallsTest_CallerEvenCalleeEven_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunTailCallsTest::dtor(this as *mut RunTailCallsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerEvenCalleeOdd_Test {
    pub base: RunTailCallsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_CallerEvenCalleeOdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeOdd_Test),
    pub delete: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeOdd_Test),
    pub SetUp: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeOdd_Test),
    pub TearDown: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeOdd_Test),
    pub TestBody: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeOdd_Test),
    pub Setup: unsafe fn(*mut RunTailCallsTest_CallerEvenCalleeOdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunTailCallsTest_CallerEvenCalleeOdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTest_CallerEvenCalleeOdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunTailCallsTest_CallerEvenCalleeOdd_Test_vtable {
        destroy: RunTailCallsTest_CallerEvenCalleeOdd_Test::dtor,
        delete: |p0| unsafe {
            RunTailCallsTest_CallerEvenCalleeOdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunTailCallsTest_CallerEvenCalleeOdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunTailCallsTest_CallerEvenCalleeOdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunTailCallsTest::ctor(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RunTailCallsTest_CallerEvenCalleeOdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 0, 1);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 0, 3);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 2, 1);
        RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, 2, 3);
    }
}

pub static RunTailCallsTest_CallerEvenCalleeOdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunTailCallsTest_CallerEvenCalleeOdd_Test_test_info_() {
    *RunTailCallsTest_CallerEvenCalleeOdd_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f862);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CallerEvenCalleeOdd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_RunTailCallsTest(),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    155,
                ),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    155,
                ),
                unique_ptr_f862::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunTailCallsTest_CallerEvenCalleeOdd_Test>>(
                        TestFactoryImpl::<RunTailCallsTest_CallerEvenCalleeOdd_Test>::internal_new_a37d1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunTailCallsTest_CallerEvenCalleeOdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunTailCallsTest::dtor(this as *mut RunTailCallsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_FuzzStackParamCount_Test {
    pub base: RunTailCallsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTailCallsTest_FuzzStackParamCount_Test_vtable {
    pub destroy: unsafe fn(*mut RunTailCallsTest_FuzzStackParamCount_Test),
    pub delete: unsafe fn(*mut RunTailCallsTest_FuzzStackParamCount_Test),
    pub SetUp: unsafe fn(*mut RunTailCallsTest_FuzzStackParamCount_Test),
    pub TearDown: unsafe fn(*mut RunTailCallsTest_FuzzStackParamCount_Test),
    pub TestBody: unsafe fn(*mut RunTailCallsTest_FuzzStackParamCount_Test),
    pub Setup: unsafe fn(*mut RunTailCallsTest_FuzzStackParamCount_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunTailCallsTest_FuzzStackParamCount_Test_VTABLE: rt::Const<(
    rt::VTable<RunTailCallsTest_FuzzStackParamCount_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunTailCallsTest_FuzzStackParamCount_Test_vtable {
        destroy: RunTailCallsTest_FuzzStackParamCount_Test::dtor,
        delete: |p0| unsafe {
            RunTailCallsTest_FuzzStackParamCount_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunTailCallsTest_FuzzStackParamCount_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunTailCallsTest_FuzzStackParamCount_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunTailCallsTest::ctor(this as *mut RunTailCallsTest);
        *(this as *mut *const rt::Table) =
            &raw const RunTailCallsTest_FuzzStackParamCount_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumTests: i32 = 20;
        let kMaxSlots: i32 = 30;
        let rng = Isolate::random_number_generator(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        for _ in 0..kNumTests {
            let n = RandomNumberGenerator::NextInt_i32(rng, kMaxSlots);
            let m = RandomNumberGenerator::NextInt_i32(rng, kMaxSlots);
            RunTailCallsTest::TestHelper(this as *mut RunTailCallsTest, n, m);
        }
    }
}

pub static RunTailCallsTest_FuzzStackParamCount_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunTailCallsTest_FuzzStackParamCount_Test_test_info_() {
    *RunTailCallsTest_FuzzStackParamCount_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6e7a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RunTailCallsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FuzzStackParamCount".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_RunTailCallsTest(),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    162,
                ),
                SuiteApiResolver::<RunTailCallsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/run-tail-calls-unittest.cc".as_ptr(),
                    162,
                ),
                unique_ptr_6e7a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunTailCallsTest_FuzzStackParamCount_Test>>(
                        TestFactoryImpl::<RunTailCallsTest_FuzzStackParamCount_Test>::internal_new_24711(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RunTailCallsTest_FuzzStackParamCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunTailCallsTest::dtor(this as *mut RunTailCallsTest); }
}
