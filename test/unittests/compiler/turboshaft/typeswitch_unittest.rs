// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/typeswitch-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{allocation_type, branch_hint, kJSArgcReceiverSlots};
use crate::src::compiler::turboshaft::assembler::{ConditionWithHint, LabelBase_0_Word32, Label_Word32};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, V_BigInt, V_Number, V_Smi, V_String_, V_Undefined, V_Word32,
};
use crate::src::compiler::turboshaft::typeswitch::TypeswitchBuilder_Assembler_VariableReducer_ref;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::tuple::{get_0_bool_V_Word32, get_1_bool_V_Word32, tuple_ConstOrV_Word32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{
    DirectHandle_BigInt, DirectHandle_Boolean, DirectHandle_Code, DirectHandle_HeapNumber, DirectHandle_Smi,
    DirectHandle_Undefined, handle_Smi,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::smi::Smi;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{__Cr_make_unique_bcec_712_2bcec, unique_ptr_73c1};
use crate::test_::unittests::copies::lib::__utility::pair::{
    get_0_bool_V_BigInt, get_0_bool_V_Number, get_0_bool_V_Smi, get_0_bool_V_String_, get_0_bool_V_Undefined,
    get_1_bool_V_BigInt, get_1_bool_V_Number, get_1_bool_V_Smi, get_1_bool_V_String_, get_1_bool_V_Undefined,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_ad9f, Assembler_VariableReducer,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TypeswitchTest, SuiteApiResolver_TypeswitchTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest_vtable {
    pub destroy: unsafe fn(*mut TypeswitchTest),
    pub delete: unsafe fn(*mut TypeswitchTest),
    pub SetUp: unsafe fn(*mut TypeswitchTest),
    pub TearDown: unsafe fn(*mut TypeswitchTest),
    pub TestBody: unsafe fn(*mut TypeswitchTest),
    pub Setup: unsafe fn(*mut TypeswitchTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypeswitchTest_VTABLE: rt::Const<(rt::VTable<TypeswitchTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypeswitchTest_vtable {
        destroy: TypeswitchTest::dtor,
        delete: |p0| unsafe {
            TypeswitchTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypeswitchTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const TypeswitchTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest_Simple_Test {
    pub base: TypeswitchTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest_Simple_Test_vtable {
    pub destroy: unsafe fn(*mut TypeswitchTest_Simple_Test),
    pub delete: unsafe fn(*mut TypeswitchTest_Simple_Test),
    pub SetUp: unsafe fn(*mut TypeswitchTest_Simple_Test),
    pub TearDown: unsafe fn(*mut TypeswitchTest_Simple_Test),
    pub TestBody: unsafe fn(*mut TypeswitchTest_Simple_Test),
    pub Setup: unsafe fn(*mut TypeswitchTest_Simple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypeswitchTest_Simple_Test_VTABLE: rt::Const<(rt::VTable<TypeswitchTest_Simple_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypeswitchTest_Simple_Test_vtable {
            destroy: TypeswitchTest_Simple_Test::dtor,
            delete: |p0| unsafe {
                TypeswitchTest_Simple_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: TypeswitchTest_Simple_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypeswitchTest_Simple_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ed029(
            test,
            this as *mut ReducerTest,
            2,
            &TypeswitchTest_Simple_Test_TestBody_Lambda {
                isolate: TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            },
        );
        let _test = rt::guard(test);
        // Run MachineLoweringReducer so that we can use BigIntEqual and
        // StringLength.
        TestInstance::Run_MachineLoweringReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let code = TestInstance::CompileAsJSBuiltin(test);
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            DirectHandle_Code::new_Code(code),
            TestInstance::GetParameterCount(test).wrapping_sub(kJSArgcReceiverSlots),
        );
        // Smi
        let mut arg = DirectHandle_Smi::new_Smi(handle_Smi(
            Smi::FromInt(18),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        ));
        let mut res = FunctionTester::CallChecked_Smi_DirectHandle_Smi(&raw mut ft, arg);
        let _cmp = CmpEQImpl_i32_i32(18, res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"18 == (*res).ToSmi().value()");
        // String
        let str_: *const i8 = c"Hello V8!".as_ptr();
        let mut res = FunctionTester::CallChecked_Smi_Handle_String_(
            &raw mut ft,
            v8_TestWithIsolate::MakeString(this as *mut v8_TestWithIsolate, str_),
        );
        let _cmp = CmpEQImpl_usize_i32(rt::strlen(str_), res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"strlen(str) == (*res).ToSmi().value()");
        // Number (HeapNumber)
        let mut arg = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
            TestWithNativeContext::factory(this as *const TestWithNativeContext) as *mut FactoryBase_Factory,
            3.14159,
        ));
        let mut res = FunctionTester::CallChecked_Smi_DirectHandle_HeapNumber(&raw mut ft, arg);
        let _cmp = CmpEQImpl_i32_i32(1001, res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"1001 == (*res).ToSmi().value()");
        // BigInt
        // Unhandled case.
        let mut arg = DirectHandle_BigInt::new_BigInt(BigInt::FromUint64_Isolate(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            1888,
            allocation_type::kYoung,
        ));
        let mut res = FunctionTester::CallChecked_Smi_DirectHandle_BigInt(&raw mut ft, arg);
        let _cmp = CmpEQImpl_i32_i32(0, res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"0 == (*res).ToSmi().value()");
        // Handled case.
        arg = DirectHandle_BigInt::new_BigInt(BigInt::FromUint64_Isolate(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            888,
            allocation_type::kYoung,
        ));
        res = FunctionTester::CallChecked_Smi_DirectHandle_BigInt(&raw mut ft, arg);
        let _cmp = CmpEQImpl_i32_i32(1002, res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"1002 == (*res).ToSmi().value()");
        // Undefined
        let mut arg = DirectHandle_Undefined::new_Undefined(FactoryBase_Factory::undefined_value(
            TestWithNativeContext::factory(this as *const TestWithNativeContext) as *mut FactoryBase_Factory,
        ));
        let mut res = FunctionTester::CallChecked_Smi_DirectHandle_Undefined(&raw mut ft, arg);
        let _cmp = CmpEQImpl_i32_i32(1003, res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"1003 == (*res).ToSmi().value()");
        // Unhandled
        let mut arg = DirectHandle_Boolean::new_True(FactoryBase_Factory::true_value(TestWithNativeContext::factory(
            this as *const TestWithNativeContext,
        )
            as *mut FactoryBase_Factory));
        let mut res = FunctionTester::CallChecked_Smi_DirectHandle_Boolean(&raw mut ft, arg);
        let _cmp = CmpEQImpl_i32_i32(0, res.op_deref().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"0 == (*res).ToSmi().value()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypeswitchTest::ctor(this as *mut TypeswitchTest);
        *(this as *mut *const rt::Table) = &raw const TypeswitchTest_Simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypeswitchTest_Simple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypeswitchTest_Simple_Test_test_info_() {
    *TypeswitchTest_Simple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73c1);
        string::ctor_0(t_1.p(), c"TypeswitchTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTypeId_TypeswitchTest(),
            SuiteApiResolver_TypeswitchTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver_TypeswitchTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_73c1::release({
                *t_4.p() = __Cr_make_unique_bcec_712_2bcec();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypeswitchTest_Simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypeswitchTest::dtor(this as *mut TypeswitchTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchTest_Simple_Test_TestBody_Lambda {
    pub isolate: *mut Isolate,
}

impl TypeswitchTest_Simple_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let arg = TestInstance::GetParameter_Object(Asm, 1);
        rt::large!(done, Label_Word32);
        Label_Word32::ctor_TestInstance(done, Asm, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        rt::large!(typeswitch_xx, TypeswitchBuilder_Assembler_VariableReducer_ref);
        TypeswitchBuilder_Assembler_VariableReducer_ref::ctor_Object(
            typeswitch_xx,
            TestInstance::call(Asm),
            Assembler_VariableReducer::data(TestInstance::call(Asm)),
            arg,
        );
        let _typeswitch_xx = rt::guard(typeswitch_xx);
        while TypeswitchBuilder_Assembler_VariableReducer_ref::NextState(typeswitch_xx) {
            let mut parts = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_Smi(typeswitch_xx, 23);
            let mut emit: *mut bool = get_0_bool_V_Smi(&raw mut parts);
            let smi: *mut V_Smi = get_1_bool_V_Smi(&raw mut parts);
            while *emit {
                AssemblerOpInterface_ad9f::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_ad9f::UntagSmi(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        *smi,
                    )),
                );
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 23);
                *emit = false;
            }
            let mut parts_2 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_String_(typeswitch_xx, 26);
            let mut emit: *mut bool = get_0_bool_V_String_(&raw mut parts_2);
            let str_: *mut V_String_ = get_1_bool_V_String_(&raw mut parts_2);
            while *emit {
                AssemblerOpInterface_ad9f::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_ad9f::StringLength(
                        &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                        *str_,
                    )),
                );
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 26);
                *emit = false;
            }
            let mut parts_3 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_Number(typeswitch_xx, 29);
            let mut emit: *mut bool = get_0_bool_V_Number(&raw mut parts_3);
            let num: *mut V_Number = get_1_bool_V_Number(&raw mut parts_3);
            while *emit {
                AssemblerOpInterface_ad9f::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1001),
                );
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 29);
                *emit = false;
            }
            let mut parts_4 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_BigInt(typeswitch_xx, 32);
            let mut emit: *mut bool = get_0_bool_V_BigInt(&raw mut parts_4);
            let bi: *mut V_BigInt = get_1_bool_V_BigInt(&raw mut parts_4);
            while *emit {
                let bi888 = AssemblerOpInterface_ad9f::HeapConstantNoHole_BigInt(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    BigInt::FromInt64_Isolate((*this).isolate, 888, allocation_type::kYoung),
                );
                AssemblerOpInterface_ad9f::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_ad9f::ConvertBooleanToWord32(
                            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                            AssemblerOpInterface_ad9f::BigIntEqual(
                                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                                *bi,
                                bi888,
                            ),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1002),
                );
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 32);
                *emit = false;
            }
            let mut parts_5 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_Undefined(typeswitch_xx, 38);
            let mut emit: *mut bool = get_0_bool_V_Undefined(&raw mut parts_5);
            let ud: *mut V_Undefined = get_1_bool_V_Undefined(&raw mut parts_5);
            while *emit {
                AssemblerOpInterface_ad9f::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1003),
                );
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 38);
                *emit = false;
            }
            let mut emit = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginDefault(typeswitch_xx);
            while emit {
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndDefault(typeswitch_xx);
                emit = false;
            }
        }
        AssemblerOpInterface_ad9f::ControlFlowHelper_Goto_Label_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            done,
            &tuple_ConstOrV_Word32_u32::new_i32_0(0),
        );
        let mut parts_6 = AssemblerOpInterface_ad9f::ControlFlowHelper_Bind_Label_Word32(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_48: *mut bool = get_0_bool_V_Word32(&raw mut parts_6);
        let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_6);
        AssemblerOpInterface_ad9f::Return(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface_ad9f::TagSmi(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(*result),
            )
            .base,
        );
    }
}
