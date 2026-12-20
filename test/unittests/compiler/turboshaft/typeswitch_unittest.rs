// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/typeswitch-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_73c1};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::string::basic_string;
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::common::globals::{allocation_type, branch_hint, kJSArgcReceiverSlots};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, ConditionWithHint, GraphEmitter_c6a5, ReducerBase, kUnknown, turboshaft_Label_6dde7,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, V, V_Number, WordWithBits};
use crate::src::compiler::turboshaft::typeswitch::TypeswitchBuilder_Assembler_VariableReducer_ref;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::tuple::get_1_bool_V_Word32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_VariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TypeswitchTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ed029(
            test,
            this as *mut ReducerTest,
            2,
            &TypeswitchTest_Simple_Test_TestBody_Lambda {
                isolate: WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
            },
        );
        let _test = rt::guard(test);
        // Run MachineLoweringReducer so that we can use BigIntEqual and
        // StringLength.
        TestInstance::Run_MachineLoweringReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let code = TestInstance::CompileAsJSBuiltin(test);
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            DirectHandle::<Code>::internal_new_T_674_f08ef(code),
            TestInstance::GetParameterCount(test).wrapping_sub(kJSArgcReceiverSlots),
        );
        // Smi
        let mut arg = DirectHandle::<Smi>::internal_new_T_674_f08ef(handle_Smi(
            Smi::FromInt(18),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        ));
        let mut res = FunctionTester::compiler_CallChecked_T_51_141d3::<Smi, Smi>(ft, arg);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(18, res.internal_op_deref_const_d0b72().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"18 == (*res).ToSmi().value()");
        // String
        let str_: *const i8 = c"Hello V8!".as_ptr();
        let mut res = FunctionTester::compiler_CallChecked_T_51_7b0ed::<String_, Smi>(
            ft,
            TestWithIsolate::MakeString(this as *mut TestWithIsolate, str_),
        );
        let _cmp = CmpEQImpl_usize_i32(rt::strlen(str_), res.internal_op_deref_const_d0b72().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"strlen(str) == (*res).ToSmi().value()");
        // Number (HeapNumber)
        let mut arg = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::factory::<WithDefaultPlatformMixin<Test>>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ) as *mut FactoryBase<Factory>,
            3.14159,
        ));
        let mut res = FunctionTester::compiler_CallChecked_T_51_141d3::<HeapNumber, Smi>(ft, arg);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1001, res.internal_op_deref_const_d0b72().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"1001 == (*res).ToSmi().value()");
        // BigInt
        // Unhandled case.
        let mut arg = DirectHandle::<BigInt>::internal_new_T_674_f08ef(BigInt::FromUint64_Isolate(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            1888,
            allocation_type::kYoung,
        ));
        let mut res = FunctionTester::compiler_CallChecked_T_51_141d3::<BigInt, Smi>(ft, arg);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, res.internal_op_deref_const_d0b72().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"0 == (*res).ToSmi().value()");
        // Handled case.
        arg = DirectHandle::<BigInt>::internal_new_T_674_f08ef(BigInt::FromUint64_Isolate(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            888,
            allocation_type::kYoung,
        ));
        res = FunctionTester::compiler_CallChecked_T_51_141d3::<BigInt, Smi>(ft, arg);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1002, res.internal_op_deref_const_d0b72().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"1002 == (*res).ToSmi().value()");
        // Undefined
        let mut arg = DirectHandle::<Undefined>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_undefined_value_cd139(WithInternalIsolateMixin::<
                WithContextMixin<TestWithIsolate>,
            >::factory::<WithDefaultPlatformMixin<Test>>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ) as *mut FactoryBase<Factory>),
        );
        let mut res = FunctionTester::compiler_CallChecked_T_51_141d3::<Undefined, Smi>(ft, arg);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1003, res.internal_op_deref_const_d0b72().base.ToSmi().value());
        rt::check!(_cmp, V8_Fatal, c"1003 == (*res).ToSmi().value()");
        // Unhandled
        let mut arg = DirectHandle::<Boolean>::internal_new_T_674_84c5b::<True>(
            FactoryBase::<Factory>::internal_true_value_175bd(WithInternalIsolateMixin::<
                WithContextMixin<TestWithIsolate>,
            >::factory::<WithDefaultPlatformMixin<Test>>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ) as *mut FactoryBase<Factory>),
        );
        let mut res = FunctionTester::compiler_CallChecked_T_51_141d3::<Boolean, Smi>(ft, arg);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, res.internal_op_deref_const_d0b72().base.ToSmi().value());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73c1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TypeswitchTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTypeId_TypeswitchTest(),
            SuiteApiResolver::<TypeswitchTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<TypeswitchTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/typeswitch-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_73c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypeswitchTest_Simple_Test>>(TestFactoryImpl::<
                    TypeswitchTest_Simple_Test,
                >::internal_new_37d81(
                ));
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
        let arg = TestInstance::GetParameter::<Object>(Asm, 1);
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_TestInstance(
            done,
            Asm,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(typeswitch_xx, TypeswitchBuilder_Assembler_VariableReducer_ref);
        TypeswitchBuilder_Assembler_VariableReducer_ref::ctor_Object(
            typeswitch_xx,
            TestInstance::call(Asm),
            Assembler_VariableReducer::data(TestInstance::call(Asm)),
            arg,
        );
        let _typeswitch_xx = rt::guard(typeswitch_xx);
        while TypeswitchBuilder_Assembler_VariableReducer_ref::NextState(typeswitch_xx) {
            let mut parts = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_Smi(typeswitch_xx, 23);
            let mut emit = __Cr_get_T_610_8d36b::<bool, V<Smi>>(&raw mut parts);
            let smi = __Cr_get_T_610_04e97::<bool, V<Smi>>(&raw mut parts);
            while *emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_UntagSmi_V_Smi_b29ae(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, *smi)));
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 23);
                *emit = false;
            }
            let mut parts_2 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_String_(typeswitch_xx, 26);
            let mut emit = __Cr_get_T_610_8d36b::<bool, V<String_>>(&raw mut parts_2);
            let str_ = __Cr_get_T_610_04e97::<bool, V<String_>>(&raw mut parts_2);
            while *emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_StringLength_V_String__4c810(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, *str_)));
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 26);
                *emit = false;
            }
            let mut parts_3 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_Number(typeswitch_xx, 29);
            let mut emit = __Cr_get_T_610_8d36b::<bool, V_Number>(&raw mut parts_3);
            while *emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1001));
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 29);
                *emit = false;
            }
            let mut parts_4 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_BigInt(typeswitch_xx, 32);
            let mut emit = __Cr_get_T_610_8d36b::<bool, V<BigInt>>(&raw mut parts_4);
            let bi = __Cr_get_T_610_04e97::<bool, V<BigInt>>(&raw mut parts_4);
            while *emit {
                let bi888 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::HeapConstantNoHole::<BigInt>(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    BigInt::FromInt64_Isolate((*this).isolate, 888, allocation_type::kYoung),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_4200d(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::ConvertBooleanToWord32(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_BigIntEqual_V_BigInt_V_BigInt_84762(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, *bi, bi888)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1002));
                // Otherwise unhandled.
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 32);
                *emit = false;
            }
            let mut parts_5 = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginCase_V_Undefined(typeswitch_xx, 38);
            let mut emit = __Cr_get_T_610_8d36b::<bool, V<Undefined>>(&raw mut parts_5);
            while *emit {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1003));
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndCase(typeswitch_xx, 38);
                *emit = false;
            }
            let mut emit = TypeswitchBuilder_Assembler_VariableReducer_ref::BeginDefault(typeswitch_xx);
            while emit {
                // Fall through.
                TypeswitchBuilder_Assembler_VariableReducer_ref::EndDefault(typeswitch_xx);
                emit = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__ac264(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_b78dc(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Word32(&raw mut parts_6);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_TagSmi_ConstOrV_Word32_u32_19090(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                ConstOrV_Word32_u32::new_Word32(*result),
            )
            .base,
        );
    }
}
