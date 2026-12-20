// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-generator-unittest.cc

use crate::copies::lib::istream::{getline, istream};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::ctype::isspace;
use crate::lib::filesystem::path;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest, allocator, make_unique};
use crate::lib::ostream::{ostream, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{CharTraitsI8, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleParamGenerator, __tuple_impl_6, make_tuple_3};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::unittests::copies::lib::algorithm::{find_if_i8, find_if_i8_reverse_iterator};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, test_not_empty,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest {
    pub base_with_context_mixin: TestWithContext,
    pub base_with_param_interface: WithParamInterface<path>,
    pub printer: BytecodeExpectationsPrinter,
}

impl BytecodeGeneratorTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_GENERATOR_TEST_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(BYTECODE_GENERATOR_TEST_VTABLE, 1);
        BytecodeExpectationsPrinter::destroy(&raw mut (*this).printer);
        WithParamInterface::<path>::destroy(rt::base_after::<TestWithContext, _, _>(this));
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *rt::base_after::<TestWithContext, _, WithParamInterface<path>>(this) = WithParamInterface::<path>::new();
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_GENERATOR_TEST_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(BYTECODE_GENERATOR_TEST_VTABLE, 1);
        (*this).printer = BytecodeExpectationsPrinter::new(TestWithIsolate::isolate(this as *const TestWithIsolate));
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).flush_bytecode, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).function_context_cells, false);
    }

    #[inline]
    pub unsafe fn printer(this: *mut Self) -> *mut BytecodeExpectationsPrinter { &raw mut (*this).printer }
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
        type_info: std::ptr::null(),
        slots: BytecodeGeneratorTestVtable {
            destroy: BytecodeGeneratorTest::destroy,
            delete: |p0| unsafe {
                BytecodeGeneratorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeGeneratorTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe {
                BytecodeGeneratorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGeneratorTest, base_with_param_interface))
                        as *mut BytecodeGeneratorTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeGeneratorTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGeneratorTest, base_with_param_interface))
                        as *mut BytecodeGeneratorTest,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(BytecodeGeneratorTest, base_with_param_interface))
                    as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static GOLDEN_FILE_DIRECTORY: rt::Global<*const i8> =
    rt::Global::new(c"test/unittests/interpreter/bytecode_expectations/".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoldenCase {
    pub snippet: string,
    pub expectation: string,
    pub line: i32,
}

impl GoldenCase {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            snippet: string::new_move(&raw mut (*other).snippet),
            expectation: string::new_move(&raw mut (*other).expectation),
            line: (*other).line,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).expectation);
        string::destroy(&raw mut (*this).snippet);
    }
}

rt::forward!(GoldenCase as NewWithZone<*mut GoldenCase, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(GoldenCase as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoldenFile {
    pub header: BytecodeExpectationsHeaderOptions,
    pub cases: vector<GoldenCase, allocator<GoldenCase>>,
}

impl GoldenFile {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            header: BytecodeExpectationsHeaderOptions::new(),
            cases: vector::<GoldenCase, allocator<GoldenCase>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<GoldenCase, allocator<GoldenCase>>::destroy_2(&raw mut (*this).cases);
        BytecodeExpectationsHeaderOptions::destroy(&raw mut (*this).header);
    }
}

impl rt::Destroy for GoldenFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut GoldenFile) { GoldenFile::destroy(this) }
}

pub unsafe fn load_golden_file(ret: *mut GoldenFile, golden_path: *const path) {
    *ret = GoldenFile::new();
    let _ret = rt::guard(ret);
    rt::object!(file = ifstream::construct(golden_path, ios_base::IN));
    check!(ifstream::is_open(file), c"file.is_open()");
    let mut parser = BytecodeExpectationsParser::new(file as *mut istream);
    {
        rt::temp!(t, BytecodeExpectationsHeaderOptions);
        BytecodeExpectationsParser::parse_header(t.p(), &raw mut parser);
        BytecodeExpectationsHeaderOptions::assign_move(&raw mut (*ret).header, t.live());
    }
    rt::scoped!(string, snippet = string::new());
    let mut line: i32 = 0;
    while BytecodeExpectationsParser::read_next_snippet(&raw mut parser, &raw mut snippet, &raw mut line) {
        rt::object!(string, expected = BytecodeExpectationsParser::read_to_next_separator(&raw mut parser));
        vector::<GoldenCase, allocator<GoldenCase>>::emplace_back_ref_2::<*mut string, string, *mut i32>(
            &raw mut (*ret).cases,
            &raw mut snippet,
            expected,
            &raw mut line,
        );
    }
    core::mem::forget(_ret);
}

pub unsafe fn build_actual(
    ret: *mut string,
    printer: *const BytecodeExpectationsPrinter,
    golden_case: *const GoldenCase,
) {
    rt::object!(actual_stream = ostringstream::construct());
    BytecodeExpectationsPrinter::print_expectation(
        printer,
        actual_stream as *mut ostream,
        &raw const (*golden_case).snippet,
    );
    ostringstream::str(ret, actual_stream);
}

pub unsafe fn build_expected(
    ret: *mut string,
    printer: *const BytecodeExpectationsPrinter,
    golden_case: *const GoldenCase,
) {
    rt::object!(expected_stream = ostringstream::construct());
    BytecodeExpectationsPrinter::print_code_snippet(
        printer,
        expected_stream as *mut ostream,
        &raw const (*golden_case).snippet,
    );
    print_string(expected_stream as *mut ostream, &raw const (*golden_case).expectation);
    ostringstream::str(ret, expected_stream);
}

/// inplace left trim
#[inline]
pub unsafe fn ltrim(str_: *mut string) {
    string::erase_with_last(
        str_,
        __wrap_iter::<*const i8>::from_ptr(string::begin_mut(str_)),
        __wrap_iter::<*const i8>::from_ptr(find_if_i8(string::begin_mut(str_), string::end_mut(str_), |ch: u8| {
            isspace(ch as i32) == 0
        })),
    );
}

/// inplace right trim
#[inline]
pub unsafe fn rtrim(str_: *mut string) {
    string::erase_with_last(
        str_,
        __wrap_iter::<*const i8>::from_ptr(
            find_if_i8_reverse_iterator(string::rbegin_mut(str_), string::rend(str_), |ch: u8| isspace(ch as i32) == 0)
                .base(),
        ),
        __wrap_iter::<*const i8>::from_ptr(string::end_mut(str_)),
    );
}

#[inline]
pub unsafe fn trim(ret: *mut string, str_: *mut string) {
    ltrim(str_);
    rtrim(str_);
    *ret = string::new_copy(str_);
}

pub unsafe fn compare_texts(
    generated: *const string,
    expected: *const string,
    golden_file: *mut path,
    start_line: i32,
) {
    rt::object!(generated_stream = istringstream::construct_copy(generated, ios_base::IN));
    rt::object!(expected_stream = istringstream::construct_copy(expected, ios_base::IN));
    rt::scoped!(string, generated_line = string::new());
    rt::scoped!(string, expected_line = string::new());
    let mut line_number = start_line;
    loop {
        getline(generated_stream as *mut istream, &raw mut generated_line);
        getline(expected_stream as *mut istream, &raw mut expected_line);
        if !ios::good(rt::virtual_base_const::<istringstream, ios>(generated_stream, -3))
            && !ios::good(rt::virtual_base_const::<istringstream, ios>(expected_stream, -3))
        {
            return;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ios::good(
                        rt::virtual_base_const::<istringstream, ios>(generated_stream, -3)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<3>(
                        Message::shl_string(
                            Message::shl_i8_array::<14>(
                                Message::shl_i8_array::<2>(
                                    Message::shl::<i32>(
                                        Message::shl_i8_array::<37>(
                                            t.live(),
                                            rt::literal(b"Expected has extra lines after line \0"),
                                        ),
                                        line_number,
                                    ),
                                    rt::literal(b"\n\0"),
                                ),
                                rt::literal(b"  Expected: '\0"),
                            ),
                            &raw const expected_line,
                        ),
                        rt::literal(b"'\n\0"),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc"),
                        129,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"generated_stream.good()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ios::good(
                        rt::virtual_base_const::<istringstream, ios>(expected_stream, -3)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<3>(
                        Message::shl_string(
                            Message::shl_i8_array::<15>(
                                Message::shl_i8_array::<2>(
                                    Message::shl::<i32>(
                                        Message::shl_i8_array::<38>(
                                            t.live(),
                                            rt::literal(b"Generated has extra lines after line \0"),
                                        ),
                                        line_number,
                                    ),
                                    rt::literal(b"\n\0"),
                                ),
                                rt::literal(b"  Generated: '\0"),
                            ),
                            &raw const generated_line,
                        ),
                        rt::literal(b"'\n\0"),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc"),
                        132,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected_stream.good()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::temp!(t, string);
            trim(t.p(), &raw mut generated_line);
            t.live();
        }
        {
            rt::temp!(t, string);
            trim(t.p(), &raw mut expected_line);
            t.live();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                &raw mut gtest_ar,
                c"expected_line".as_ptr(),
                c"generated_line".as_ptr(),
                &raw const expected_line,
                &raw const generated_line,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<2>(
                        Message::shl::<i32>(
                            Message::shl_i8_array::<2>(
                                Message::shl_path(
                                    Message::shl_i8_array::<18>(t.live(), rt::literal(b"Inputs differ at \0")),
                                    golden_file,
                                ),
                                rt::literal(b":\0"),
                            ),
                            line_number,
                        ),
                        rt::literal(b"\n\0"),
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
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

impl BytecodeGeneratorInitTestHasGoldenFilesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vector<path, allocator<path>>, golden_files = collect_golden_files(*GOLDEN_FILE_DIRECTORY.p()));
        check!(!vector::<path, allocator<path>>::empty(golden_files), c"!golden_files.empty()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BytecodeGeneratorInitTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HasGoldenFiles".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 145)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(), 145), UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BytecodeGeneratorInitTestHasGoldenFilesTest>, UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest>(TestFactoryImpl::<BytecodeGeneratorInitTestHasGoldenFilesTest>::new_bytecode_generator_init_test_has_golden_files_test())).0) as *mut TestFactoryBase)
    };
}

impl BytecodeGeneratorInitTestHasGoldenFilesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(BYTECODE_GENERATOR_INIT_TEST_HAS_GOLDEN_FILES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: BytecodeGeneratorInitTestHasGoldenFilesTestVtable {
        destroy: BytecodeGeneratorInitTestHasGoldenFilesTest::destroy,
        delete: |p0| unsafe {
            BytecodeGeneratorInitTestHasGoldenFilesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeGeneratorInitTestHasGoldenFilesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTestExpectationNonEmptyTest {
    pub base: BytecodeGeneratorTest,
}

impl BytecodeGeneratorTestExpectationNonEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(GoldenFile, golden = load_golden_file(WithParamInterface::<path>::get_param()));
        for golden_case in rt::each(
            vector::<GoldenCase, allocator<GoldenCase>>::begin_mut(&raw mut (*golden).cases).__i,
            vector::<GoldenCase, allocator<GoldenCase>>::end_mut(&raw mut (*golden).cases).__i,
        ) {
            rt::scoped!(string, expectation = string::new_copy(&raw const (*golden_case).expectation));
            {
                rt::temp!(t, string);
                trim(t.p(), &raw mut expectation);
                t.live();
            }
            check!(!string::empty(&raw const expectation), c"!expectation.empty()");
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = BytecodeGeneratorTestExpectationNonEmptyTest::add_to_registry();
}

impl BytecodeGeneratorTestExpectationNonEmptyTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeGeneratorTest::destroy(this as *mut BytecodeGeneratorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_generator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"BytecodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    151,
                ))
                .0,
            ),
            c"BytecodeGeneratorTest".as_ptr(),
            c"ExpectationNonEmpty".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, path>>()) as *mut TestMetaFactory<Self, path>,
                TestMetaFactory::<Self, path>::new(),
            ) as *mut TestMetaFactoryBase<path>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                151,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeGeneratorTest::construct(this as *mut BytecodeGeneratorTest);
        *(this as *mut *const rt::Table) = rt::table!(BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: BytecodeGeneratorTestExpectationNonEmptyTestVtable {
            destroy: BytecodeGeneratorTestExpectationNonEmptyTest::destroy,
            delete: |p0| unsafe {
                BytecodeGeneratorTestExpectationNonEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BytecodeGeneratorTestExpectationNonEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe {
                BytecodeGeneratorTestExpectationNonEmptyTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface))
                        as *mut BytecodeGeneratorTestExpectationNonEmptyTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeGeneratorTestExpectationNonEmptyTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface))
                        as *mut BytecodeGeneratorTestExpectationNonEmptyTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(BytecodeGeneratorTestExpectationNonEmptyTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTestCompilationMatchesExpectationTest {
    pub base: BytecodeGeneratorTest,
}

impl BytecodeGeneratorTestCompilationMatchesExpectationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(GoldenFile, golden = load_golden_file(WithParamInterface::<path>::get_param()));
        BytecodeExpectationsPrinter::set_options(
            BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest),
            &raw const (*golden).header,
        );
        for golden_case in rt::each(
            vector::<GoldenCase, allocator<GoldenCase>>::begin_mut(&raw mut (*golden).cases).__i,
            vector::<GoldenCase, allocator<GoldenCase>>::end_mut(&raw mut (*golden).cases).__i,
        ) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, path);
                build_actual(t.p(), BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest), golden_case);
                compare_texts(
                    t.live(),
                    {
                        build_expected(
                            t_2.p(),
                            BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest),
                            golden_case,
                        );
                        t_2.live()
                    },
                    {
                        *t_3.p() = path::new_copy(WithParamInterface::<path>::get_param());
                        t_3.live()
                    },
                    (*golden_case).line,
                );
            }
        }
    }
}

pub static BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_bytecode_generator_test_compilation_matches_expectation_test_gtest_registering_dummy() {
    *BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_GTEST_REGISTERING_DUMMY.p() =
        BytecodeGeneratorTestCompilationMatchesExpectationTest::add_to_registry();
}

impl BytecodeGeneratorTestCompilationMatchesExpectationTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeGeneratorTest::destroy(this as *mut BytecodeGeneratorTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_generator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"BytecodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    160,
                ))
                .0,
            ),
            c"BytecodeGeneratorTest".as_ptr(),
            c"CompilationMatchesExpectation".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, path>>()) as *mut TestMetaFactory<Self, path>,
                TestMetaFactory::<Self, path>::new(),
            ) as *mut TestMetaFactoryBase<path>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                160,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeGeneratorTest::construct(this as *mut BytecodeGeneratorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: BytecodeGeneratorTestCompilationMatchesExpectationTestVtable {
            destroy: BytecodeGeneratorTestCompilationMatchesExpectationTest::destroy,
            delete: |p0| unsafe {
                BytecodeGeneratorTestCompilationMatchesExpectationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BytecodeGeneratorTestCompilationMatchesExpectationTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeGeneratorTestCompilationMatchesExpectationTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<path> {
            destroy: |p0| unsafe {
                BytecodeGeneratorTestCompilationMatchesExpectationTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeGeneratorTestCompilationMatchesExpectationTest,
                    base.base_with_param_interface
                ))
                    as *mut BytecodeGeneratorTestCompilationMatchesExpectationTest)
            },
            delete: |p0| unsafe {
                BytecodeGeneratorTestCompilationMatchesExpectationTest::destroy((p0 as *mut u8).sub(offset_of!(
                    BytecodeGeneratorTestCompilationMatchesExpectationTest,
                    base.base_with_param_interface
                ))
                    as *mut BytecodeGeneratorTestCompilationMatchesExpectationTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeGeneratorTestCompilationMatchesExpectationTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<path>,
) {
    if always_false() {
        // Run the BytecodeGeneratorTest for each golden file
        // in the golden file directory.
        // Print the golden file's filename, without the
        // extension, as the test value.
        test_not_empty::<path>(|ret: *mut string, info: *const TestParamInfo<path>| {
            rt::scoped!(path, file = path::new_copy(&raw const (*info).param));
            // A CHECK_EQ here breaks the macro expansion somehow.
            rt::check!(
                !{
                    rt::temp!(t, path);
                    rt::temp!(t_2, string);
                    path::string(t_2.p(), {
                        path::extension(t.p(), &raw const file);
                        t.live()
                    });
                    !!!eq_str(t_2.live(), c".golden".as_ptr())
                },
                v8_fatal,
                c"\".golden\" == file.extension().string()"
            );
            {
                rt::temp!(t, path);
                path::stem(t.p(), &raw const file);
                path::string(ret, t.live());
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
            rt::temp!(t_3, ParamGenerator<path>);
            values_in_vector::<path>(t_3.p(), {
                collect_golden_files(t_2.p(), *GOLDEN_FILE_DIRECTORY.p());
                t_2.live()
            });
            make_tuple_3::<
                TupleParamGenerator<
                    __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
                >,
                *mut ParamGenerator<path>,
                *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
                ParamGenerator<path>,
                GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
            >(
                &raw mut t, t_3.live(), &mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure { _empty: 0 }
            );
        }
        let _t = rt::guard(&raw mut t);
    }
    (|ret: *mut string, info: *const TestParamInfo<path>| {
        rt::scoped!(path, file = path::new_copy(&raw const (*info).param));
        rt::check!(
            !{
                rt::temp!(t, path);
                rt::temp!(t_2, string);
                path::string(t_2.p(), {
                    path::extension(t.p(), &raw const file);
                    t.live()
                });
                !!!eq_str(t_2.live(), c".golden".as_ptr())
            },
            v8_fatal,
            c"\".golden\" == file.extension().string()"
        );
        {
            rt::temp!(t, path);
            path::stem(t.p(), &raw const file);
            path::string(ret, t.live());
        }
        return;
    })(ret, info);
}

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generator_(ret: *mut ParamGenerator<path>) {
    // Run the BytecodeGeneratorTest for each golden file
    // in the golden file directory.
    {
        rt::temp!(t, vector<path, allocator<path>>);
        collect_golden_files(t.p(), *GOLDEN_FILE_DIRECTORY.p());
        values_in_vector::<path>(ret, t.live());
    }
}

pub static GTEST_ALL_GOLDEN_BYTECODE_GENERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_all_golden_bytecode_generator_test_dummy() {
    *GTEST_ALL_GOLDEN_BYTECODE_GENERATOR_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_generator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"BytecodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    182,
                ))
                .0,
            ),
            &mut rt::scoped(string::with_s(c"AllGolden".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(gtest_all_golden_bytecode_generator_test_eval_generator_),
            Some(gtest_all_golden_bytecode_generator_test_eval_generate_name_),
            c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
            182,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure {
    pub _empty: u8,
}
