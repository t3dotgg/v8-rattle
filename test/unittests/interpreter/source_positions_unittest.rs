// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/source-positions-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_i32_TestCaseData};
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::lib::tuple::make_tuple_5726;
use crate::test_::unittests::interpreter::source_position_matcher::SourcePositionMatcher;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface, WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    Combine_ee55, ValuesIn_TestCaseData_16, Values_i32_i32_i32,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder_c81c, ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry,
    TestMetaFactory, TestMetaFactoryBase, TestParamInfo, internal_DefaultParamName_T_384_2e593,
};
use rt::offset_of;

pub const kUseFilterExpressionPositions: i32 = 1 << 2;

pub const kUseReo: i32 = 1 << 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCaseData {
    pub script_: *const i8,
    pub declaration_parameters_: *const i8,
    pub arguments_: *const i8,
}

impl TestCaseData {
    #[inline]
    pub unsafe fn new(script: *const i8, declaration_parameters: *const i8, arguments: *const i8) -> Self {
        Self { script_: script, declaration_parameters_: declaration_parameters, arguments_: arguments }
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> *const i8 { (*this).script_ }

    #[inline]
    pub unsafe fn declaration_parameters(this: *const Self) -> *const i8 { (*this).declaration_parameters_ }

    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *const i8 { (*this).arguments_ }
}

pub static kTestCaseData: rt::Late<[TestCaseData; 16]> = rt::Late::zeroed();

pub unsafe fn start_kTestCaseData() {
    *kTestCaseData.start() = [TestCaseData::new(c"var x = (y = 3) + (x = y); return x + y;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = 55;\nvar y = x + (x = 1) + (x = 2) + (x = 3);\nreturn y;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = 10; return x >>> 3;\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = 0; return x || (1, 2, 3);\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"return a || (a, b, a, b, c = 5, 3);\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 3; var b = 4; a = b; b = a; a = b; return a;\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 1; return [[a, 2], [a + 2]];\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 1; if (a || a < 0) { return 1; }\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var b;b = a.name;b = a.name;a.name = a;b = a.name;a.name = a;return b;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var sum = 0;\nouter: {\n  for (var x = 0; x < 10; ++x) {\n    for (var y = 0; y < 3; ++y) {\n      ++sum;\n      if (x + y == 12) { break outer; }\n    }\n  }\n}\nreturn sum;\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 1;switch (a) {  case 1: return a * a + 1;  case 1: break;  case 2: return (a = 3) * a + (a = 4);  case 3:}return a;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"for (var p of [0, 1, 2]) {}".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = { 'a': 1, 'b': 2 };for (x['a'] of [1,2,3]) { return x['a']; }".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"while (x == 4) {\n  var y = x + 1;\n  if (y == 2) break;\n  for (z['a'] of [0]) {\n    x += (x *= 3) + y;  }\n}\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"function g(a, b) { return a.func(b + b, b); }\ng(new (function Obj() { this.func = function() { return; }})(), 1)\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"return some_global[name];".as_ptr(), c"name".as_ptr(), c"'a'".as_ptr())];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTest {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub base_WithParamInterface_tuple_i32_TestCaseData: WithParamInterface<tuple_i32_TestCaseData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTest_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTest),
    pub delete: unsafe fn(*mut SourcePositionTest),
    pub SetUp: unsafe fn(*mut SourcePositionTest),
    pub TearDown: unsafe fn(*mut SourcePositionTest),
    pub TestBody: unsafe fn(*mut SourcePositionTest),
    pub Setup: unsafe fn(*mut SourcePositionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTest_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTest_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_i32_TestCaseData>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionTest_vtable {
            destroy: SourcePositionTest::dtor,
            delete: |p0| unsafe {
                SourcePositionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SourcePositionTest, base_WithParamInterface_tuple_i32_TestCaseData) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_i32_TestCaseData> {
            destroy: |p0| unsafe {
                SourcePositionTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SourcePositionTest, base_WithParamInterface_tuple_i32_TestCaseData))
                        as *mut SourcePositionTest,
                )
            },
            delete: |p0| unsafe {
                SourcePositionTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SourcePositionTest, base_WithParamInterface_tuple_i32_TestCaseData))
                        as *mut SourcePositionTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SourcePositionTest, base_WithParamInterface_tuple_i32_TestCaseData))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SourcePositionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        (*this).base_WithParamInterface_tuple_i32_TestCaseData =
            WithParamInterface::<tuple_i32_TestCaseData>::testing_new_55fe0();
        *(this as *mut *const rt::Table) = &raw const SourcePositionTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_tuple_i32_TestCaseData.vptr =
            &raw const SourcePositionTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<tuple_i32_TestCaseData>::testing_dtor_d4495(
            &raw mut (*this).base_WithParamInterface_tuple_i32_TestCaseData,
        );
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).enable_lazy_source_positions, false);
    }

    pub unsafe fn MakeScript(
        ret: *mut basic_string<i8>,
        function_body: *const i8,
        function_decl_params: *const i8,
        function_args: *const i8,
    ) {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"function test_function".as_ptr()),
                    c"(".as_ptr(),
                ),
                function_decl_params,
            ),
            c") {".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, function_body);
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"}".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"test_function(".as_ptr()),
                function_args,
            ),
            c");".as_ptr(),
        );
        ostringstream::str__const(ret, os);
    }

    pub unsafe fn MakeBytecode(
        this: *mut Self,
        optimization_bitmap: i32,
        function_body: *const i8,
        function_decl_params: *const i8,
        function_args: *const i8,
    ) -> Handle<BytecodeArray> {
        rt::local!(source, basic_string<i8>);
        Self::MakeScript(source, function_body, function_decl_params, function_args);
        let _source = rt::guard(source);
        Self::SetOptimizationFlags(this, optimization_bitmap);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            WithContextMixin::<TestWithIsolate>::context::<WithDefaultPlatformMixin<Test>>(
                this as *const WithContextMixin<TestWithIsolate>,
            ),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                <basic_string<i8>>::__Cr_c_str_const_e0295(source),
                new_string_type::kNormal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Value>>(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                WithContextMixin::<TestWithIsolate>::context::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithContextMixin<TestWithIsolate>,
                ),
            ))];
        }
        let api_function = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                &WithContextMixin::<TestWithIsolate>::context::<WithDefaultPlatformMixin<Test>>(
                    this as *const WithContextMixin<TestWithIsolate>,
                ),
            ))),
            WithContextMixin::<TestWithIsolate>::context::<WithDefaultPlatformMixin<Test>>(
                this as *const WithContextMixin<TestWithIsolate>,
            ),
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"test_function".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        ))
        .v8_As_const_432_fa655::<Function>();
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const api_function), false),
            SourceLocation::CurrentIfDebug(),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        )
    }

    pub unsafe fn SetOptimizationFlags(this: *mut Self, optimization_bitmap: i32) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).ignition_reo,
            if (optimization_bitmap & kUseReo) != 0 { true } else { false },
        );
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).ignition_filter_expression_positions,
            if (optimization_bitmap & kUseFilterExpressionPositions) != 0 { true } else { false },
        );
    }

    pub unsafe fn SourcePositionsMatch(
        this: *mut Self,
        optimization_bitmap: i32,
        function_body: *const i8,
        function_decl_params: *const i8,
        function_args: *const i8,
    ) -> bool {
        let unoptimized_bytecode = Self::MakeBytecode(this, 0, function_body, function_decl_params, function_args);
        let optimized_bytecode =
            Self::MakeBytecode(this, optimization_bitmap, function_body, function_decl_params, function_args);
        let mut matcher = rt::room!(SourcePositionMatcher);
        if !SourcePositionMatcher::Match(&raw mut matcher, unoptimized_bytecode, optimized_bytecode) {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTest_SourcePositionsEquivalent_Test {
    pub base: SourcePositionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTest_SourcePositionsEquivalent_Test_vtable {
    pub destroy: unsafe fn(*mut SourcePositionTest_SourcePositionsEquivalent_Test),
    pub delete: unsafe fn(*mut SourcePositionTest_SourcePositionsEquivalent_Test),
    pub SetUp: unsafe fn(*mut SourcePositionTest_SourcePositionsEquivalent_Test),
    pub TearDown: unsafe fn(*mut SourcePositionTest_SourcePositionsEquivalent_Test),
    pub TestBody: unsafe fn(*mut SourcePositionTest_SourcePositionsEquivalent_Test),
    pub Setup:
        unsafe fn(*mut SourcePositionTest_SourcePositionsEquivalent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourcePositionTest_SourcePositionsEquivalent_Test_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTest_SourcePositionsEquivalent_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_i32_TestCaseData>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionTest_SourcePositionsEquivalent_Test_vtable {
            destroy: SourcePositionTest_SourcePositionsEquivalent_Test::dtor,
            delete: |p0| unsafe {
                SourcePositionTest_SourcePositionsEquivalent_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SourcePositionTest_SourcePositionsEquivalent_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SourcePositionTest_SourcePositionsEquivalent_Test,
            base.base_WithParamInterface_tuple_i32_TestCaseData
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_i32_TestCaseData> {
            destroy: |p0| unsafe {
                SourcePositionTest_SourcePositionsEquivalent_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SourcePositionTest_SourcePositionsEquivalent_Test,
                    base.base_WithParamInterface_tuple_i32_TestCaseData
                ))
                    as *mut SourcePositionTest_SourcePositionsEquivalent_Test)
            },
            delete: |p0| unsafe {
                SourcePositionTest_SourcePositionsEquivalent_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SourcePositionTest_SourcePositionsEquivalent_Test,
                    base.base_WithParamInterface_tuple_i32_TestCaseData
                ))
                    as *mut SourcePositionTest_SourcePositionsEquivalent_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SourcePositionTest_SourcePositionsEquivalent_Test,
                    base.base_WithParamInterface_tuple_i32_TestCaseData
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SourcePositionTest_SourcePositionsEquivalent_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SourcePositionTest, tuple_i32_TestCaseData>::AddTestPattern_TestMetaFactoryBase_tuple_i32_TestCaseData_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SourcePositionTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SourcePositionTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 188);
                t_2.live()
            }), c"SourcePositionTest".as_ptr(), c"SourcePositionsEquivalent".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_i32_TestCaseData>>()) as *mut TestMetaFactory<Self, tuple_i32_TestCaseData>, TestMetaFactory::<Self, tuple_i32_TestCaseData>::internal_new_99fc8()) as *mut TestMetaFactoryBase<tuple_i32_TestCaseData>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 188);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SourcePositionTest::ctor(this as *mut SourcePositionTest);
        *(this as *mut *const rt::Table) =
            &raw const SourcePositionTest_SourcePositionsEquivalent_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_i32_TestCaseData.vptr =
            &raw const SourcePositionTest_SourcePositionsEquivalent_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // int optimization_bitmap
        let (optimization_bitmap, test_case_data) =
            (*WithParamInterface::<tuple_i32_TestCaseData>::testing_GetParam_84335()).parts_cb9cc();
        rt::check!(SourcePositionTest::SourcePositionsMatch(this as *mut SourcePositionTest, optimization_bitmap, TestCaseData::script(&raw const test_case_data), TestCaseData::declaration_parameters(&raw const test_case_data), TestCaseData::arguments(&raw const test_case_data)), V8_Fatal, c"SourcePositionsMatch(optimization_bitmap, test_case_data.script(), test_case_data.declaration_parameters(), test_case_data.arguments())");
    }
}

pub static SourcePositionTest_SourcePositionsEquivalent_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_SourcePositionTest_SourcePositionsEquivalent_Test_gtest_registering_dummy_() {
    *SourcePositionTest_SourcePositionsEquivalent_Test_gtest_registering_dummy_.p() =
        SourcePositionTest_SourcePositionsEquivalent_Test::AddToRegistry();
}

impl SourcePositionTest_SourcePositionsEquivalent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SourcePositionTest::dtor(this as *mut SourcePositionTest); }
}

pub unsafe fn gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<tuple_i32_TestCaseData>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<CartesianProductHolder_c81c>);
        {
            rt::temp!(t_2, ParamGenerator<TestCaseData>);
            rt::temp!(t_1, CartesianProductHolder_c81c);
            Combine_ee55(
                t_1.p(),
                Values_i32_i32_i32(kUseReo, kUseFilterExpressionPositions, kUseReo | kUseFilterExpressionPositions),
                {
                    ValuesIn_TestCaseData_16(t_2.p(), kTestCaseData.p());
                    t_2.live()
                },
            );
            make_tuple_5726(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<tuple_i32_TestCaseData>(ret, info);
}

pub unsafe fn gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_EvalGenerator_(
    ret: *mut ParamGenerator<tuple_i32_TestCaseData>,
) {
    {
        rt::temp!(t_2, ParamGenerator<TestCaseData>);
        rt::temp!(t_1, CartesianProductHolder_c81c);
        Combine_ee55(
            t_1.p(),
            Values_i32_i32_i32(kUseReo, kUseFilterExpressionPositions, kUseReo | kUseFilterExpressionPositions),
            {
                ValuesIn_TestCaseData_16(t_2.p(), kTestCaseData.p());
                t_2.live()
            },
        );
        CartesianProductHolder_c81c::to_ParamGenerator_tuple_i32_TestCaseData_i32_TestCaseData(ret, t_1.live());
    }
}

pub static gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_dummy_() {
    *gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<SourcePositionTest, tuple_i32_TestCaseData>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SourcePositionTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"SourcePositionTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        201,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(
                    t_4.p(),
                    c"SourcePositionsEquivalentTestCases".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_EvalGenerator_),
            Some(gtest_SourcePositionsEquivalentTestCasesSourcePositionTest_EvalGenerateName_),
            c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(),
            201,
        )
    };
}
