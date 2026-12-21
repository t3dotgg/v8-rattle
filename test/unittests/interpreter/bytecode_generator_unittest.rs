// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-generator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::copies::lib::istream::getline;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::find_if;
use crate::lib::ctype::isspace;
use crate::lib::filesystem::path;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest, allocator, make_unique};
use crate::lib::ostream::print_string;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleParamGenerator, __tuple_impl_6, make_tuple_with_2_args_2};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::{
    BytecodeExpectationsHeaderOptions, BytecodeExpectationsParser, collect_golden_files,
};
use crate::test_::unittests::interpreter::bytecode_expectations_printer::BytecodeExpectationsPrinter;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in_vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, test_not_empty,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest {
    pub base_with_context_mixin: TestWithContext,
    pub base_with_param_interface: WithParamInterface<path>,
    pub printer: BytecodeExpectationsPrinter,
}

rt::derives!(BytecodeGeneratorTest, base_with_context_mixin: TestWithContext);

impl BytecodeGeneratorTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_VTABLE, 1));
        self.printer.destroy();
        rt::base_after!(self.p(), TestWithContext, WithParamInterface<path>).destroy();
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *rt::base_after!(self.p(), TestWithContext, WithParamInterface<path>).m() = WithParamInterface::<path>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_VTABLE, 1));
        self.m().printer = BytecodeExpectationsPrinter::new(TestWithIsolate::isolate(self));
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.enable_lazy_source_positions.set(false);
        V8_FLAGS.lazy.set(false);
        V8_FLAGS.flush_bytecode.set(false);
        V8_FLAGS.function_context_cells.set(false);
    }

    #[inline]
    pub unsafe fn printer(&self) -> Ptr<BytecodeExpectationsPrinter> { self.printer.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTestVtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorTest),
    pub delete: unsafe fn(*mut BytecodeGeneratorTest),
    pub set_up: unsafe fn(*mut BytecodeGeneratorTest),
    pub tear_down: unsafe fn(*mut BytecodeGeneratorTest),
    pub test_body: unsafe fn(*mut BytecodeGeneratorTest),
    pub setup: unsafe fn(*mut BytecodeGeneratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_GENERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorTestVtable>,
    rt::VTable<WithParamInterfaceVtable<path>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeGeneratorTestVtable {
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
        offset_to_top: -(offset_of!(BytecodeGeneratorTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeGeneratorTest, base_with_param_interface))
                    .cast::<BytecodeGeneratorTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeGeneratorTest, base_with_param_interface))
                    .cast::<BytecodeGeneratorTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(BytecodeGeneratorTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static GOLDEN_FILE_DIRECTORY: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"test/unittests/interpreter/bytecode_expectations/".as_ptr()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoldenCase {
    pub snippet: string,
    pub expectation: string,
    pub line: i32,
}

impl GoldenCase {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            snippet: string::new_move(other.snippet.p()),
            expectation: string::new_move(other.expectation.p()),
            line: other.line,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.expectation.destroy();
        self.snippet.destroy();
    }
}

rt::forward!(GoldenCase as NewWithZone<Ptr<GoldenCase>, false, (), (), (), false>: new(other: Ptr<GoldenCase>) -> Self = Self::new_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoldenFile {
    pub header: BytecodeExpectationsHeaderOptions,
    pub cases: vector<GoldenCase, allocator<GoldenCase>>,
}

impl GoldenFile {
    #[inline]
    pub unsafe fn new() -> Self { Self { header: BytecodeExpectationsHeaderOptions::new(), cases: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.cases.destroy_2();
        self.header.destroy();
    }
}

impl rt::Destroy for GoldenFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut GoldenFile) { GoldenFile::destroy(&*this) }
}

pub unsafe fn load_golden_file(ret: Ptr<GoldenFile>, golden_path: Ptr<path>) {
    *ret.m() = GoldenFile::new();
    let _ret = rt::guard(ret);
    rt::object!(file = ifstream::construct(golden_path, ios_base::IN));
    check!(file.is_open(), c"file.is_open()");
    let parser = BytecodeExpectationsParser::new(file.cast());
    {
        rt::object!(BytecodeExpectationsHeaderOptions, t = parser.parse_header());
        ret.header.assign_move(t);
    }
    rt::scoped!(string, snippet = string::new());
    let mut line: i32 = 0;
    while parser.read_next_snippet(snippet.p(), line.p()) {
        rt::object!(string, expected = parser.read_to_next_separator());
        ret.cases.emplace_back_4::<string, string, i32>(snippet.p(), expected, line.p());
    }
    core::mem::forget(_ret);
}

pub unsafe fn build_actual(ret: Ptr<string>, printer: Ptr<BytecodeExpectationsPrinter>, golden_case: Ptr<GoldenCase>) {
    rt::object!(actual_stream = ostringstream::construct());
    printer.print_expectation(actual_stream.cast(), golden_case.snippet.p());
    actual_stream.str(ret);
}

pub unsafe fn build_expected(
    ret: Ptr<string>,
    printer: Ptr<BytecodeExpectationsPrinter>,
    golden_case: Ptr<GoldenCase>,
) {
    rt::object!(expected_stream = ostringstream::construct());
    printer.print_code_snippet(expected_stream.cast(), golden_case.snippet.p());
    print_string(expected_stream.cast(), golden_case.expectation.p());
    expected_stream.str(ret);
}

/// inplace left trim
#[inline]
pub unsafe fn ltrim(str_: Ptr<string>) {
    str_.erase_with_last(
        __wrap_iter::from_ptr(str_.begin_mut()),
        __wrap_iter::from_ptr(find_if::<_, u8, _>(str_.begin_mut(), str_.end_mut(), |ch: u8| isspace(ch as i32) == 0)),
    );
}

/// inplace right trim
#[inline]
pub unsafe fn rtrim(str_: Ptr<string>) {
    str_.erase_with_last(
        __wrap_iter::from_ptr(
            find_if::<_, u8, _>(str_.rbegin_mut(), str_.rend(), |ch: u8| isspace(ch as i32) == 0).base(),
        ),
        __wrap_iter::from_ptr(str_.end_mut()),
    );
}

#[inline]
pub unsafe fn trim(ret: Ptr<string>, str_: Ptr<string>) {
    ltrim(str_);
    rtrim(str_);
    *ret.m() = string::new_copy(str_);
}

pub unsafe fn compare_texts(generated: Ptr<string>, expected: Ptr<string>, golden_file: Ptr<path>, start_line: i32) {
    rt::object!(generated_stream = istringstream::construct_copy(generated, ios_base::IN));
    rt::object!(expected_stream = istringstream::construct_copy(expected, ios_base::IN));
    rt::scoped!(string, generated_line = string::new());
    rt::scoped!(string, expected_line = string::new());
    let mut line_number = start_line;
    loop {
        getline(generated_stream.cast(), generated_line.p());
        getline(expected_stream.cast(), expected_line.p());
        if !rt::virtual_base::<istringstream, ios>(generated_stream, -3).good()
            && !rt::virtual_base::<istringstream, ios>(expected_stream, -3).good()
        {
            return;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        rt::virtual_base::<istringstream, ios>(generated_stream, -3).good()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a = t
                        .shl_i8_array::<37>(Ptr::new(rt::literal(b"Expected has extra lines after line \0")))
                        .shl(line_number)
                        .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                        .shl_i8_array::<14>(Ptr::new(rt::literal(b"  Expected: '\0")))
                        .shl_string(expected_line.p())
                        .shl_i8_array::<3>(Ptr::new(rt::literal(b"'\n\0")));
                    let a_2 = string_view::of(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"generated_stream.good()".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a_2,
                            129,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        rt::virtual_base::<istringstream, ios>(expected_stream, -3).good()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    let a = t
                        .shl_i8_array::<38>(Ptr::new(rt::literal(b"Generated has extra lines after line \0")))
                        .shl(line_number)
                        .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                        .shl_i8_array::<15>(Ptr::new(rt::literal(b"  Generated: '\0")))
                        .shl_string(generated_line.p())
                        .shl_i8_array::<3>(Ptr::new(rt::literal(b"'\n\0")));
                    let a_2 = string_view::of(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"expected_stream.good()".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a_2,
                            132,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(a);
                }
                return;
            }
        }
        {
            rt::object!(string, t = trim(generated_line.p()));
        }
        {
            rt::object!(string, t = trim(expected_line.p()));
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"expected_line".p(), c"generated_line".p(), expected_line.p(), generated_line.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<18>(Ptr::new(rt::literal(b"Inputs differ at \0")))
                    .shl_path(golden_file)
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b":\0")))
                    .shl(line_number)
                    .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                        138,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        }
        line_number = line_number.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorInitTestHasGoldenFilesTest {
    pub base: Test,
}

rt::derives!(BytecodeGeneratorInitTestHasGoldenFilesTest, base: Test);

impl BytecodeGeneratorInitTestHasGoldenFilesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(vector<path, allocator<path>>, golden_files = collect_golden_files(*GOLDEN_FILE_DIRECTORY.p()));
        check!(!golden_files.empty(), c"!golden_files.empty()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeGeneratorInitTest".p(), rt::zeroed!(allocator<i8>))).0), c"HasGoldenFiles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest>(TestFactoryImpl::<BytecodeGeneratorInitTestHasGoldenFilesTest>::new_bytecode_generator_init_test_has_golden_files_test())).0).release().cast())
    };
}

impl BytecodeGeneratorInitTestHasGoldenFilesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_INIT_TEST_HAS_GOLDEN_FILES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorInitTestHasGoldenFilesTestVtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorInitTestHasGoldenFilesTest),
    pub delete: unsafe fn(*mut BytecodeGeneratorInitTestHasGoldenFilesTest),
    pub set_up: unsafe fn(*mut BytecodeGeneratorInitTestHasGoldenFilesTest),
    pub tear_down: unsafe fn(*mut BytecodeGeneratorInitTestHasGoldenFilesTest),
    pub test_body: unsafe fn(*mut BytecodeGeneratorInitTestHasGoldenFilesTest),
    pub setup: unsafe fn(*mut BytecodeGeneratorInitTestHasGoldenFilesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_GENERATOR_INIT_TEST_HAS_GOLDEN_FILES_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorInitTestHasGoldenFilesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeGeneratorInitTestHasGoldenFilesTestVtable {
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
pub struct BytecodeGeneratorTestExpectationNonEmptyTest {
    pub base: BytecodeGeneratorTest,
}

rt::derives!(BytecodeGeneratorTestExpectationNonEmptyTest, base: BytecodeGeneratorTest);

impl BytecodeGeneratorTestExpectationNonEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(GoldenFile, golden = load_golden_file(WithParamInterface::<path>::get_param()));
        for golden_case in rt::each(golden.cases.begin_mut().__i, golden.cases.end_mut().__i) {
            rt::scoped!(string, expectation = string::new_copy(golden_case.expectation.p()));
            {
                rt::object!(string, t = trim(expectation.p()));
            }
            check!(!expectation.empty(), c"!expectation.empty()");
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = BytecodeGeneratorTestExpectationNonEmptyTest::add_to_registry();
}

impl BytecodeGeneratorTestExpectationNonEmptyTest {
    #[inline]
    pub unsafe fn destroy(&self) { BytecodeGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_bytecode_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"BytecodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        151,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"BytecodeGeneratorTest".p(),
                c"ExpectationNonEmpty".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, path>>()).cast::<TestMetaFactory<Self, path>>(),
                    TestMetaFactory::<Self, path>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        151,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTestExpectationNonEmptyTestVtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorTestExpectationNonEmptyTest),
    pub delete: unsafe fn(*mut BytecodeGeneratorTestExpectationNonEmptyTest),
    pub set_up: unsafe fn(*mut BytecodeGeneratorTestExpectationNonEmptyTest),
    pub tear_down: unsafe fn(*mut BytecodeGeneratorTestExpectationNonEmptyTest),
    pub test_body: unsafe fn(*mut BytecodeGeneratorTestExpectationNonEmptyTest),
    pub setup: unsafe fn(*mut BytecodeGeneratorTestExpectationNonEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorTestExpectationNonEmptyTestVtable>,
    rt::VTable<WithParamInterfaceVtable<path>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeGeneratorTestExpectationNonEmptyTestVtable {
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
        offset_to_top: -(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface))
                    .cast::<BytecodeGeneratorTestExpectationNonEmptyTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface))
                    .cast::<BytecodeGeneratorTestExpectationNonEmptyTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTestCompilationMatchesExpectationTest {
    pub base: BytecodeGeneratorTest,
}

rt::derives!(BytecodeGeneratorTestCompilationMatchesExpectationTest, base: BytecodeGeneratorTest);

impl BytecodeGeneratorTestCompilationMatchesExpectationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(GoldenFile, golden = load_golden_file(WithParamInterface::<path>::get_param()));
        self.printer().set_options(golden.header.p());
        for golden_case in rt::each(golden.cases.begin_mut().__i, golden.cases.end_mut().__i) {
            rt::object!(string, t = build_actual(self.printer(), golden_case));
            rt::object!(string, t_2 = build_expected(self.printer(), golden_case));
            rt::scoped!(path, t_3 = path::new_copy(WithParamInterface::<path>::get_param()));
            compare_texts(t, t_2, t_3.p(), golden_case.line);
        }
    }
}

pub static BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_bytecode_generator_test_compilation_matches_expectation_test_gtest_registering_dummy() {
    *BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        BytecodeGeneratorTestCompilationMatchesExpectationTest::add_to_registry();
}

impl BytecodeGeneratorTestCompilationMatchesExpectationTest {
    #[inline]
    pub unsafe fn destroy(&self) { BytecodeGeneratorTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_bytecode_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"BytecodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        160,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"BytecodeGeneratorTest".p(),
                c"CompilationMatchesExpectation".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, path>>()).cast::<TestMetaFactory<Self, path>>(),
                    TestMetaFactory::<Self, path>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        160,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeGeneratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTestCompilationMatchesExpectationTestVtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorTestCompilationMatchesExpectationTest),
    pub delete: unsafe fn(*mut BytecodeGeneratorTestCompilationMatchesExpectationTest),
    pub set_up: unsafe fn(*mut BytecodeGeneratorTestCompilationMatchesExpectationTest),
    pub tear_down: unsafe fn(*mut BytecodeGeneratorTestCompilationMatchesExpectationTest),
    pub test_body: unsafe fn(*mut BytecodeGeneratorTestCompilationMatchesExpectationTest),
    pub setup:
        unsafe fn(*mut BytecodeGeneratorTestCompilationMatchesExpectationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorTestCompilationMatchesExpectationTestVtable>,
    rt::VTable<WithParamInterfaceVtable<path>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeGeneratorTestCompilationMatchesExpectationTestVtable {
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
        offset_to_top: -(offset_of!(
            BytecodeGeneratorTestCompilationMatchesExpectationTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeGeneratorTestCompilationMatchesExpectationTest,
                        base.base_with_param_interface
                    ))
                    .cast::<BytecodeGeneratorTestCompilationMatchesExpectationTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        BytecodeGeneratorTestCompilationMatchesExpectationTest,
                        base.base_with_param_interface
                    ))
                    .cast::<BytecodeGeneratorTestCompilationMatchesExpectationTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            BytecodeGeneratorTestCompilationMatchesExpectationTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<path>,
) {
    gtest_all_golden_bytecode_generator_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<path>>,
) {
    if always_false() {
        // Run the BytecodeGeneratorTest for each golden file
        // in the golden file directory.
        // Print the golden file's filename, without the
        // extension, as the test value.
        test_not_empty::<path>(|ret: Ptr<string>, info: Ptr<TestParamInfo<path>>| {
            rt::scoped!(path, file = path::new_copy(info.param.p()));
            // A CHECK_EQ here breaks the macro expansion somehow.
            rt::check!(
                !{
                    rt::temp!(t, path);
                    file.extension(t.p());
                    rt::temp!(t_2, string);
                    t.live().string(t_2.p());
                    !!!eq_str(t_2.live(), c".golden".p())
                },
                v8_fatal,
                c"\".golden\" == file.extension().string()"
            );
            {
                rt::temp!(t, path);
                file.stem(t.p());
                t.live().string(ret);
            }
            return;
        });
        let mut t = rt::room!(
            TupleParamGenerator<
                __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
            >
        );
        {
            rt::temp!(t_2, vector<path, allocator<path>>);
            collect_golden_files(t_2.p(), *GOLDEN_FILE_DIRECTORY.p());
            rt::temp!(t_3, ParamGenerator<path>);
            values_in_vector::<path>(t_3.p(), t_2.live());
            make_tuple_with_2_args_2::<
                _,
                _,
                _,
                Ptr<ParamGenerator<path>>,
                Ptr<GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
            >(
                t.p(),
                t_3.live(),
                Ptr::to(&mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure { _empty: 0 }),
            );
        }
        let _t = rt::guard(t.p());
    }
    (|ret: Ptr<string>, info: Ptr<TestParamInfo<path>>| {
        rt::scoped!(path, file = path::new_copy(info.param.p()));
        rt::check!(
            !{
                rt::temp!(t, path);
                file.extension(t.p());
                rt::temp!(t_2, string);
                t.live().string(t_2.p());
                !!!eq_str(t_2.live(), c".golden".p())
            },
            v8_fatal,
            c"\".golden\" == file.extension().string()"
        );
        {
            rt::temp!(t, path);
            file.stem(t.p());
            t.live().string(ret);
        }
        return;
    })(ret, info);
}

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generator_plain(p0: *mut ParamGenerator<path>) {
    gtest_all_golden_bytecode_generator_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generator_(ret: Ptr<ParamGenerator<path>>) {
    // Run the BytecodeGeneratorTest for each golden file
    // in the golden file directory.
    rt::temp!(t, vector<path, allocator<path>>);
    collect_golden_files(t.p(), *GOLDEN_FILE_DIRECTORY.p());
    values_in_vector(ret, t.live());
}

pub static GTEST_ALL_GOLDEN_BYTECODE_GENERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_all_golden_bytecode_generator_test_dummy() {
    *GTEST_ALL_GOLDEN_BYTECODE_GENERATOR_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_bytecode_generator_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"BytecodeGeneratorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        182,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"AllGolden".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_all_golden_bytecode_generator_test_eval_generator_plain),
                Some(gtest_all_golden_bytecode_generator_test_eval_generate_name_plain),
                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".p(),
                182,
            )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure {
    pub _empty: u8,
}
