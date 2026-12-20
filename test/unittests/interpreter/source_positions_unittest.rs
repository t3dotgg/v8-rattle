// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/source-positions-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::tuple::{TupleCartesianProductHolder, make_tuple};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::lib::tuple::{TupleI32TestCaseData, TupleI32ValueArray};
use crate::test_::unittests::interpreter::source_position_matcher::SourcePositionMatcher;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    combine, values_in, values_with_3_args,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder, ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry,
    TestMetaFactory, TestMetaFactoryBase, TestParamInfo, default_param_name,
};
use rt::offset_of;

pub const USE_FILTER_EXPRESSION_POSITIONS: i32 = 1 << 2;

pub const USE_REO: i32 = 1 << 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCaseData {
    pub script: *const i8,
    pub declaration_parameters: *const i8,
    pub arguments: *const i8,
}

impl TestCaseData {
    #[inline]
    pub unsafe fn new(script: *const i8, declaration_parameters: *const i8, arguments: *const i8) -> Self {
        Self { script, declaration_parameters, arguments }
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> *const i8 { (*this).script }

    #[inline]
    pub unsafe fn declaration_parameters(this: *const Self) -> *const i8 { (*this).declaration_parameters }

    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *const i8 { (*this).arguments }
}

pub static TEST_CASE_DATA: rt::Late<[TestCaseData; 16]> = rt::Late::zeroed();

pub unsafe fn start_test_case_data() {
    *TEST_CASE_DATA.start() = [TestCaseData::new(c"var x = (y = 3) + (x = y); return x + y;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = 55;\nvar y = x + (x = 1) + (x = 2) + (x = 3);\nreturn y;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = 10; return x >>> 3;\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = 0; return x || (1, 2, 3);\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"return a || (a, b, a, b, c = 5, 3);\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 3; var b = 4; a = b; b = a; a = b; return a;\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 1; return [[a, 2], [a + 2]];\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 1; if (a || a < 0) { return 1; }\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var b;b = a.name;b = a.name;a.name = a;b = a.name;a.name = a;return b;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var sum = 0;\nouter: {\n  for (var x = 0; x < 10; ++x) {\n    for (var y = 0; y < 3; ++y) {\n      ++sum;\n      if (x + y == 12) { break outer; }\n    }\n  }\n}\nreturn sum;\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var a = 1;switch (a) {  case 1: return a * a + 1;  case 1: break;  case 2: return (a = 3) * a + (a = 4);  case 3:}return a;".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"for (var p of [0, 1, 2]) {}".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"var x = { 'a': 1, 'b': 2 };for (x['a'] of [1,2,3]) { return x['a']; }".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"while (x == 4) {\n  var y = x + 1;\n  if (y == 2) break;\n  for (z['a'] of [0]) {\n    x += (x *= 3) + y;  }\n}\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"function g(a, b) { return a.func(b + b, b); }\ng(new (function Obj() { this.func = function() { return; }})(), 1)\n".as_ptr(), rt::EMPTY.as_ptr(), rt::EMPTY.as_ptr()), TestCaseData::new(c"return some_global[name];".as_ptr(), c"name".as_ptr(), c"'a'".as_ptr())];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTest {
    pub base_with_context_mixin: TestWithContext,
    pub base_with_param_interface: WithParamInterface<TupleI32TestCaseData>,
}

impl SourcePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *rt::base_after::<TestWithContext, _, WithParamInterface<TupleI32TestCaseData>>(this) =
            WithParamInterface::<TupleI32TestCaseData>::new();
        *(this as *mut *const rt::Table) = rt::table!(SOURCE_POSITION_TEST_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(SOURCE_POSITION_TEST_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<TupleI32TestCaseData>::destroy(rt::base_after::<TestWithContext, _, _>(this));
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTest),
    pub delete: unsafe fn(*mut SourcePositionTest),
    pub set_up: unsafe fn(*mut SourcePositionTest),
    pub tear_down: unsafe fn(*mut SourcePositionTest),
    pub test_body: unsafe fn(*mut SourcePositionTest),
    pub setup: unsafe fn(*mut SourcePositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TupleI32TestCaseData>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SourcePositionTestVtable {
            destroy: SourcePositionTest::destroy,
            delete: |p0| unsafe {
                SourcePositionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SourcePositionTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleI32TestCaseData> {
            destroy: |p0| unsafe {
                SourcePositionTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SourcePositionTest, base_with_param_interface))
                        as *mut SourcePositionTest,
                )
            },
            delete: |p0| unsafe {
                SourcePositionTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SourcePositionTest, base_with_param_interface))
                        as *mut SourcePositionTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SourcePositionTest, base_with_param_interface)) as *mut rt::c_void
                );
            },
            _of: PhantomData,
        },
    },
));

impl SourcePositionTest {
    pub unsafe fn make_script(
        ret: *mut string,
        function_body: *const i8,
        function_decl_params: *const i8,
        function_args: *const i8,
    ) {
        rt::object!(os = ostringstream::construct());
        print_str(
            print_str(
                print_str(print_str(os as *mut ostream, c"function test_function".as_ptr()), c"(".as_ptr()),
                function_decl_params,
            ),
            c") {".as_ptr(),
        );
        print_str(os as *mut ostream, function_body);
        print_str(os as *mut ostream, c"}".as_ptr());
        print_str(print_str(print_str(os as *mut ostream, c"test_function(".as_ptr()), function_args), c");".as_ptr());
        ostringstream::str(ret, os);
    }

    pub unsafe fn make_bytecode(
        this: *mut Self,
        optimization_bitmap: i32,
        function_body: *const i8,
        function_decl_params: *const i8,
        function_args: *const i8,
    ) -> Handle<BytecodeArray> {
        rt::object!(string, source = Self::make_script(function_body, function_decl_params, function_args));
        Self::set_optimization_flags(this, optimization_bitmap);
        let script = MaybeLocal::<Script>::to_local_checked_script(&mut Script::compile(
            TestWithContext::context(this as *const TestWithContext),
            MaybeLocal::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                string::c_str_i8(source),
                NewStringType::Normal,
                -1,
            )),
            ptr::null_mut(),
        ));
        use_!(Use::new(&mut Script::run(
            Local::arrow(&raw const script),
            TestWithContext::context(this as *const TestWithContext)
        )));
        let api_function = MaybeLocal::<Value>::to_local_checked_value(&mut Object::get(
            Local::arrow(&Context::global(Local::arrow(&TestWithContext::context(this as *const TestWithContext)))),
            TestWithContext::context(this as *const TestWithContext),
            Local::from_local(MaybeLocal::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"test_function".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
        ))
        .as_function();
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            Local::deref(&raw const api_function),
        ));
        handle::<BytecodeArray, Tagged<BytecodeArray>>(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        )
    }

    pub unsafe fn set_optimization_flags(this: *mut Self, optimization_bitmap: i32) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).ignition_reo,
            if (optimization_bitmap & USE_REO) != 0 { true } else { false },
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).ignition_filter_expression_positions,
            if (optimization_bitmap & USE_FILTER_EXPRESSION_POSITIONS) != 0 { true } else { false },
        );
    }

    pub unsafe fn source_positions_match(
        this: *mut Self,
        optimization_bitmap: i32,
        function_body: *const i8,
        function_decl_params: *const i8,
        function_args: *const i8,
    ) -> bool {
        let unoptimized_bytecode = Self::make_bytecode(this, 0, function_body, function_decl_params, function_args);
        let optimized_bytecode =
            Self::make_bytecode(this, optimization_bitmap, function_body, function_decl_params, function_args);
        let mut matcher = rt::room!(SourcePositionMatcher);
        if !SourcePositionMatcher::match_(&raw mut matcher, unoptimized_bytecode, optimized_bytecode) {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTestSourcePositionsEquivalentTest {
    pub base: SourcePositionTest,
}

impl SourcePositionTestSourcePositionsEquivalentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // int optimization_bitmap
        let (optimization_bitmap, test_case_data) = (*WithParamInterface::<TupleI32TestCaseData>::get_param()).parts();
        check!(SourcePositionTest::source_positions_match(this as *mut SourcePositionTest, optimization_bitmap, TestCaseData::script(&raw const test_case_data), TestCaseData::declaration_parameters(&raw const test_case_data), TestCaseData::arguments(&raw const test_case_data)), c"SourcePositionsMatch(optimization_bitmap, test_case_data.script(), test_case_data.declaration_parameters(), test_case_data.arguments())");
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = SourcePositionTestSourcePositionsEquivalentTest::add_to_registry();
}

impl SourcePositionTestSourcePositionsEquivalentTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SourcePositionTest::destroy(this as *mut SourcePositionTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_source_position_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_value(c"SourcePositionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_value(
                        c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    188,
                ))
                .0,
            ),
            c"SourcePositionTest".as_ptr(),
            c"SourcePositionsEquivalent".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, TupleI32TestCaseData>>())
                    as *mut TestMetaFactory<Self, TupleI32TestCaseData>,
                TestMetaFactory::<Self, TupleI32TestCaseData>::new(),
            ) as *mut TestMetaFactoryBase<TupleI32TestCaseData>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                188,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SourcePositionTest::construct(this as *mut SourcePositionTest);
        *(this as *mut *const rt::Table) = rt::table!(SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTestSourcePositionsEquivalentTestVtable {
    pub destroy: unsafe fn(*mut SourcePositionTestSourcePositionsEquivalentTest),
    pub delete: unsafe fn(*mut SourcePositionTestSourcePositionsEquivalentTest),
    pub set_up: unsafe fn(*mut SourcePositionTestSourcePositionsEquivalentTest),
    pub tear_down: unsafe fn(*mut SourcePositionTestSourcePositionsEquivalentTest),
    pub test_body: unsafe fn(*mut SourcePositionTestSourcePositionsEquivalentTest),
    pub setup: unsafe fn(*mut SourcePositionTestSourcePositionsEquivalentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SourcePositionTestSourcePositionsEquivalentTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TupleI32TestCaseData>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: SourcePositionTestSourcePositionsEquivalentTestVtable {
                destroy: SourcePositionTestSourcePositionsEquivalentTest::destroy,
                delete: |p0| unsafe {
                    SourcePositionTestSourcePositionsEquivalentTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: SourcePositionTestSourcePositionsEquivalentTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(SourcePositionTestSourcePositionsEquivalentTest, base.base_with_param_interface)
                as isize),
            type_info: ptr::null(),
            slots: WithParamInterfaceVtable::<TupleI32TestCaseData> {
                destroy: |p0| unsafe {
                    SourcePositionTestSourcePositionsEquivalentTest::destroy((p0 as *mut u8).sub(offset_of!(
                        SourcePositionTestSourcePositionsEquivalentTest,
                        base.base_with_param_interface
                    ))
                        as *mut SourcePositionTestSourcePositionsEquivalentTest)
                },
                delete: |p0| unsafe {
                    SourcePositionTestSourcePositionsEquivalentTest::destroy((p0 as *mut u8).sub(offset_of!(
                        SourcePositionTestSourcePositionsEquivalentTest,
                        base.base_with_param_interface
                    ))
                        as *mut SourcePositionTestSourcePositionsEquivalentTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        SourcePositionTestSourcePositionsEquivalentTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: PhantomData,
            },
        },
    ));

pub unsafe fn gtest_source_positions_equivalent_test_cases_source_position_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<TupleI32TestCaseData>,
) {
    if always_false() {
        let mut t = rt::room!(TupleCartesianProductHolder<CartesianProductHolder<TupleI32ValueArray>>);
        {
            rt::temp!(t_2, ParamGenerator<TestCaseData>);
            rt::temp!(t_3, CartesianProductHolder<TupleI32ValueArray>);
            combine::<ParamGenerator<TestCaseData>, TupleI32ValueArray, _>(
                t_3.p(),
                values_with_3_args(USE_REO, USE_FILTER_EXPRESSION_POSITIONS, USE_REO | USE_FILTER_EXPRESSION_POSITIONS),
                {
                    values_in::<TestCaseData, 16>(t_2.p(), TEST_CASE_DATA.p());
                    t_2.live()
                },
            );
            make_tuple(&raw mut t, t_3.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_source_positions_equivalent_test_cases_source_position_test_eval_generator_(
    ret: *mut ParamGenerator<TupleI32TestCaseData>,
) {
    {
        rt::temp!(t, ParamGenerator<TestCaseData>);
        rt::temp!(t_2, CartesianProductHolder<TupleI32ValueArray>);
        combine::<ParamGenerator<TestCaseData>, TupleI32ValueArray, _>(
            t_2.p(),
            values_with_3_args(USE_REO, USE_FILTER_EXPRESSION_POSITIONS, USE_REO | USE_FILTER_EXPRESSION_POSITIONS),
            {
                values_in::<TestCaseData, 16>(t.p(), TEST_CASE_DATA.p());
                t.live()
            },
        );
        CartesianProductHolder::<TupleI32ValueArray>::to_param_generator::<i32, TestCaseData, _>(ret, t_2.live());
    }
}

pub static GTEST_SOURCE_POSITIONS_EQUIVALENT_TEST_CASES_SOURCE_POSITION_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_source_positions_equivalent_test_cases_source_position_test_dummy() {
    *GTEST_SOURCE_POSITIONS_EQUIVALENT_TEST_CASES_SOURCE_POSITION_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_source_position_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_value(c"SourcePositionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_value(
                        c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    201,
                ))
                .0,
            ),
            &mut rt::scoped(string::with_value(
                c"SourcePositionsEquivalentTestCases".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            Some(gtest_source_positions_equivalent_test_cases_source_position_test_eval_generator_),
            Some(gtest_source_positions_equivalent_test_cases_source_position_test_eval_generate_name_),
            c"../../test/unittests/interpreter/source-positions-unittest.cc".as_ptr(),
            201,
        )
    };
}
