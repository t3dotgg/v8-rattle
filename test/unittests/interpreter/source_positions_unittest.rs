// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/source-positions-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::lib::memory::allocator;
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::tuple::{TupleCartesianProductHolder, make_tuple};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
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
    CartesianProductHolder, ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub const USE_FILTER_EXPRESSION_POSITIONS: i32 = 1 << 2;

pub const USE_REO: i32 = 1 << 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCaseData {
    pub script: Ptr<i8>,
    pub declaration_parameters: Ptr<i8>,
    pub arguments: Ptr<i8>,
}

impl TestCaseData {
    #[inline]
    pub unsafe fn new(script: Ptr<i8>, declaration_parameters: Ptr<i8>, arguments: Ptr<i8>) -> Self {
        Self { script, declaration_parameters, arguments }
    }

    #[inline]
    pub unsafe fn script(&self) -> Ptr<i8> { self.script }

    #[inline]
    pub unsafe fn declaration_parameters(&self) -> Ptr<i8> { self.declaration_parameters }

    #[inline]
    pub unsafe fn arguments(&self) -> Ptr<i8> { self.arguments }
}

pub static TEST_CASE_DATA: rt::Late<[TestCaseData; 16]> = rt::Late::zeroed();

pub unsafe fn start_test_case_data() {
    *TEST_CASE_DATA.start().m() = [TestCaseData::new(c"var x = (y = 3) + (x = y); return x + y;".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var x = 55;\nvar y = x + (x = 1) + (x = 2) + (x = 3);\nreturn y;".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var x = 10; return x >>> 3;\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var x = 0; return x || (1, 2, 3);\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"return a || (a, b, a, b, c = 5, 3);\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var a = 3; var b = 4; a = b; b = a; a = b; return a;\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var a = 1; return [[a, 2], [a + 2]];\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var a = 1; if (a || a < 0) { return 1; }\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var b;b = a.name;b = a.name;a.name = a;b = a.name;a.name = a;return b;".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var sum = 0;\nouter: {\n  for (var x = 0; x < 10; ++x) {\n    for (var y = 0; y < 3; ++y) {\n      ++sum;\n      if (x + y == 12) { break outer; }\n    }\n  }\n}\nreturn sum;\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var a = 1;switch (a) {  case 1: return a * a + 1;  case 1: break;  case 2: return (a = 3) * a + (a = 4);  case 3:}return a;".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"for (var p of [0, 1, 2]) {}".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"var x = { 'a': 1, 'b': 2 };for (x['a'] of [1,2,3]) { return x['a']; }".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"while (x == 4) {\n  var y = x + 1;\n  if (y == 2) break;\n  for (z['a'] of [0]) {\n    x += (x *= 3) + y;  }\n}\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"function g(a, b) { return a.func(b + b, b); }\ng(new (function Obj() { this.func = function() { return; }})(), 1)\n".p(), Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr())), TestCaseData::new(c"return some_global[name];".p(), c"name".p(), c"'a'".p())];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTest {
    pub base_with_context_mixin: TestWithContext,
    pub base_with_param_interface: WithParamInterface<TupleI32TestCaseData>,
}

rt::derives!(SourcePositionTest, base_with_context_mixin: TestWithContext);

impl SourcePositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *rt::base_after!(self.p(), TestWithContext, WithParamInterface<TupleI32TestCaseData>).m() =
            WithParamInterface::<TupleI32TestCaseData>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SOURCE_POSITION_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(SOURCE_POSITION_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TestWithContext, WithParamInterface<TupleI32TestCaseData>).destroy();
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self);
    }

    #[inline]
    pub unsafe fn set_up_test_suite() { V8_FLAGS.enable_lazy_source_positions.set(false); }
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SourcePositionTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleI32TestCaseData> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SourcePositionTest, base_with_param_interface))
                    .cast::<SourcePositionTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SourcePositionTest, base_with_param_interface))
                    .cast::<SourcePositionTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SourcePositionTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

impl SourcePositionTest {
    pub unsafe fn make_script(
        ret: Ptr<string>,
        function_body: Ptr<i8>,
        function_decl_params: Ptr<i8>,
        function_args: Ptr<i8>,
    ) {
        rt::object!(os = ostringstream::construct());
        print_str(
            print_str(print_str(print_str(os.cast(), c"function test_function".p()), c"(".p()), function_decl_params),
            c") {".p(),
        );
        print_str(os.cast(), function_body);
        print_str(os.cast(), c"}".p());
        print_str(print_str(print_str(os.cast(), c"test_function(".p()), function_args), c");".p());
        os.str(ret);
    }

    pub unsafe fn make_bytecode(
        &self,
        optimization_bitmap: i32,
        function_body: Ptr<i8>,
        function_decl_params: Ptr<i8>,
        function_args: Ptr<i8>,
    ) -> Handle_2<BytecodeArray> {
        rt::object!(string, source = Self::make_script(function_body, function_decl_params, function_args));
        self.set_optimization_flags(optimization_bitmap);
        let script = Ptr::to(&mut Script::compile(
            self.context(),
            Ptr::to(&mut String::new_from_utf8(
                TestWithIsolate::isolate(self),
                source.c_str(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked(),
            Ptr::null(),
        ))
        .to_local_checked();
        use_2!(Use::new(Ptr::to(&mut script.run(self.context()))));
        let api_function = Ptr::to(
            &mut self.context().global().get(
                self.context(),
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(
                        TestWithIsolate::isolate(self),
                        c"test_function".p(),
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked(),
                ),
            ),
        )
        .to_local_checked()
        .as_function();
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            api_function.deref(),
        ));
        handle(
            function.shared().get_bytecode_array_isolate(TestWithIsolate::i_isolate(self)),
            TestWithIsolate::i_isolate(self),
        )
    }

    pub unsafe fn set_optimization_flags(&self, optimization_bitmap: i32) {
        V8_FLAGS.ignition_reo.set(if (optimization_bitmap & USE_REO) != 0 { true } else { false });
        V8_FLAGS
            .ignition_filter_expression_positions
            .set(if (optimization_bitmap & USE_FILTER_EXPRESSION_POSITIONS) != 0 { true } else { false });
    }

    pub unsafe fn source_positions_match(
        &self,
        optimization_bitmap: i32,
        function_body: Ptr<i8>,
        function_decl_params: Ptr<i8>,
        function_args: Ptr<i8>,
    ) -> bool {
        let unoptimized_bytecode = self.make_bytecode(0, function_body, function_decl_params, function_args);
        let optimized_bytecode =
            self.make_bytecode(optimization_bitmap, function_body, function_decl_params, function_args);
        let matcher = rt::room!(SourcePositionMatcher);
        if !matcher.match_(unoptimized_bytecode, optimized_bytecode) {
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

rt::derives!(SourcePositionTestSourcePositionsEquivalentTest, base: SourcePositionTest);

impl SourcePositionTestSourcePositionsEquivalentTest {
    pub unsafe fn test_body(&self) {
        // int optimization_bitmap
        let (optimization_bitmap, test_case_data) = WithParamInterface::<TupleI32TestCaseData>::get_param().parts();
        check!(self.source_positions_match(optimization_bitmap, test_case_data.script(), test_case_data.declaration_parameters(), test_case_data.arguments()), c"SourcePositionsMatch(optimization_bitmap, test_case_data.script(), test_case_data.declaration_parameters(), test_case_data.arguments())");
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = SourcePositionTestSourcePositionsEquivalentTest::add_to_registry();
}

impl SourcePositionTestSourcePositionsEquivalentTest {
    #[inline]
    pub unsafe fn destroy(&self) { SourcePositionTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_source_position_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/source-positions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        188,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SourcePositionTest".p(),
                c"SourcePositionsEquivalent".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleI32TestCaseData>>())
                        .cast::<TestMetaFactory<Self, TupleI32TestCaseData>>(),
                    TestMetaFactory::<Self, TupleI32TestCaseData>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/source-positions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        188,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SourcePositionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SOURCE_POSITION_TEST_SOURCE_POSITIONS_EQUIVALENT_TEST_VTABLE, 1));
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
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SourcePositionTestSourcePositionsEquivalentTestVtable {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SourcePositionTestSourcePositionsEquivalentTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleI32TestCaseData> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SourcePositionTestSourcePositionsEquivalentTest, base.base_with_param_interface))
                    .cast::<SourcePositionTestSourcePositionsEquivalentTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SourcePositionTestSourcePositionsEquivalentTest, base.base_with_param_interface))
                    .cast::<SourcePositionTestSourcePositionsEquivalentTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            SourcePositionTestSourcePositionsEquivalentTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_source_positions_equivalent_test_cases_source_position_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<TupleI32TestCaseData>,
) {
    gtest_source_positions_equivalent_test_cases_source_position_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_source_positions_equivalent_test_cases_source_position_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<TupleI32TestCaseData>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleCartesianProductHolder<CartesianProductHolder<TupleI32ValueArray>>);
        {
            let a =
                values_with_3_args(USE_REO, USE_FILTER_EXPRESSION_POSITIONS, USE_REO | USE_FILTER_EXPRESSION_POSITIONS);
            rt::temp!(t_2, ParamGenerator<TestCaseData>);
            values_in::<TestCaseData, 16>(t_2.p(), TEST_CASE_DATA.p());
            rt::temp!(t_3, CartesianProductHolder<TupleI32ValueArray>);
            combine::<ParamGenerator<TestCaseData>, TupleI32ValueArray, _>(t_3.p(), a, t_2.live());
            make_tuple(t.p(), t_3.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_source_positions_equivalent_test_cases_source_position_test_eval_generator_plain(
    p0: *mut ParamGenerator<TupleI32TestCaseData>,
) {
    gtest_source_positions_equivalent_test_cases_source_position_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_source_positions_equivalent_test_cases_source_position_test_eval_generator_(
    ret: Ptr<ParamGenerator<TupleI32TestCaseData>>,
) {
    let a = values_with_3_args(USE_REO, USE_FILTER_EXPRESSION_POSITIONS, USE_REO | USE_FILTER_EXPRESSION_POSITIONS);
    rt::temp!(t, ParamGenerator<TestCaseData>);
    values_in::<TestCaseData, 16>(t.p(), TEST_CASE_DATA.p());
    rt::temp!(t_2, CartesianProductHolder<TupleI32ValueArray>);
    combine::<ParamGenerator<TestCaseData>, TupleI32ValueArray, _>(t_2.p(), a, t.live());
    t_2.live().to_param_generator::<i32, TestCaseData, _>(ret);
}

pub static GTEST_SOURCE_POSITIONS_EQUIVALENT_TEST_CASES_SOURCE_POSITION_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_source_positions_equivalent_test_cases_source_position_test_dummy() {
    *GTEST_SOURCE_POSITIONS_EQUIVALENT_TEST_CASES_SOURCE_POSITION_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_source_position_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"SourcePositionTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/source-positions-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        201,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"SourcePositionsEquivalentTestCases".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Some(gtest_source_positions_equivalent_test_cases_source_position_test_eval_generator_plain),
                Some(gtest_source_positions_equivalent_test_cases_source_position_test_eval_generate_name_plain),
                c"../../test/unittests/interpreter/source-positions-unittest.cc".p(),
                201,
            )
    };
}
