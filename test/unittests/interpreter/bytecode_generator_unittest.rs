// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-generator-unittest.cc

use crate::copies::lib::istream::{basic_istream, getline};
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::algorithm::find_if;
use crate::lib::ctype::isspace;
use crate::lib::filesystem::path;
use crate::lib::fstream::basic_ifstream;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{__wrap_iter, reverse_iterator};
use crate::lib::memory::{UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest, allocator, make_unique};
use crate::lib::ostream::{basic_ostream, print_string};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure;
use crate::lib::vector::{VectorGoldenCase, VectorPath};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::copies::lib::sstream::basic_istringstream;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::unittests::copies::lib::algorithm::find_if_i8;
use crate::test_::unittests::copies::lib::tuple::make_tuple_path;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::{
    BytecodeExpectationsHeaderOptions, BytecodeExpectationsParser, collect_golden_files,
};
use crate::test_::unittests::interpreter::bytecode_expectations_printer::BytecodeExpectationsPrinter;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterface_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in_vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, test_not_empty,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest {
    pub base_with_context_mixin: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub base_with_param_interface: WithParamInterface_2<path>,
    pub printer: BytecodeExpectationsPrinter,
}

impl BytecodeGeneratorTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BYTECODE_GENERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const BYTECODE_GENERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
        BytecodeExpectationsPrinter::destroy(&raw mut (*this).printer);
        WithParamInterface_2::<path>::destroy(&raw mut (*this).base_with_param_interface);
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<path>::new();
        *(this as *mut *const rt::Table) = &raw const BYTECODE_GENERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr =
            &raw const BYTECODE_GENERATOR_TEST_VTABLE.0.1.slots as *const rt::Table;
        BytecodeExpectationsPrinter::construct(
            &raw mut (*this).printer,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
        );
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
    rt::VTable<WithParamInterface<path>>,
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
        slots: WithParamInterface::<path> {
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
    pub snippet: basic_string<i8>,
    pub expectation: basic_string<i8>,
    pub line: i32,
}

impl GoldenCase {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).snippet, &raw mut (*p1).snippet);
        <basic_string<i8>>::construct_move(&raw mut (*this).expectation, &raw mut (*p1).expectation);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).expectation);
        <basic_string<i8>>::destroy(&raw mut (*this).snippet);
    }
}

impl ConstructCopy<*mut GoldenCase, 0, (), (), (), (), (), (), (), (), (), (), 0> for GoldenCase {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { GoldenCase::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for GoldenCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GoldenCase::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoldenFile {
    pub header: BytecodeExpectationsHeaderOptions,
    pub cases: VectorGoldenCase,
}

impl GoldenFile {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeExpectationsHeaderOptions::construct(&raw mut (*this).header);
        (*this).cases = VectorGoldenCase::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorGoldenCase::destroy_2(&raw mut (*this).cases);
        BytecodeExpectationsHeaderOptions::destroy(&raw mut (*this).header);
    }
}

impl rt::Destroy for GoldenFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut GoldenFile) { GoldenFile::destroy(this) }
}

pub unsafe fn load_golden_file(ret: *mut GoldenFile, golden_path: *const path) {
    GoldenFile::construct(ret);
    let _ret = rt::guard(ret);
    rt::object!(file = basic_ifstream::construct(golden_path, ios_base::IN));
    check!(basic_ifstream::is_open(file), c"file.is_open()");
    let mut parser = BytecodeExpectationsParser::new(file as *mut basic_istream);
    {
        rt::temp!(t, BytecodeExpectationsHeaderOptions);
        BytecodeExpectationsParser::parse_header(t.p(), &raw mut parser);
        BytecodeExpectationsHeaderOptions::assign_move(&raw mut (*ret).header, t.live());
    }
    rt::object!(basic_string<i8>, snippet = <basic_string<i8>>::construct());
    let mut line: i32 = 0;
    while BytecodeExpectationsParser::read_next_snippet(&raw mut parser, snippet, &raw mut line) {
        rt::object!(basic_string<i8>, expected = BytecodeExpectationsParser::read_to_next_separator(&raw mut parser));
        VectorGoldenCase::emplace_back_ref::<*mut basic_string<i8>, basic_string<i8>, *mut i32>(
            &raw mut (*ret).cases,
            snippet,
            expected,
            &raw mut line,
        );
    }
    core::mem::forget(_ret);
}

pub unsafe fn build_actual(
    ret: *mut basic_string<i8>,
    printer: *const BytecodeExpectationsPrinter,
    golden_case: *const GoldenCase,
) {
    rt::object!(actual_stream = basic_ostringstream::construct());
    BytecodeExpectationsPrinter::print_expectation(
        printer,
        actual_stream as *mut basic_ostream,
        &raw const (*golden_case).snippet,
    );
    basic_ostringstream::str(ret, actual_stream);
}

pub unsafe fn build_expected(
    ret: *mut basic_string<i8>,
    printer: *const BytecodeExpectationsPrinter,
    golden_case: *const GoldenCase,
) {
    rt::object!(expected_stream = basic_ostringstream::construct());
    BytecodeExpectationsPrinter::print_code_snippet(
        printer,
        expected_stream as *mut basic_ostream,
        &raw const (*golden_case).snippet,
    );
    print_string(expected_stream as *mut basic_ostream, &raw const (*golden_case).expectation);
    basic_ostringstream::str(ret, expected_stream);
}

/// inplace left trim
#[inline]
pub unsafe fn ltrim(str_: *mut basic_string<i8>) {
    <basic_string<i8>>::erase_with_last(
        str_,
        __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::begin(str_)),
        __wrap_iter::<*const i8>::from_ptr(find_if_i8(
            <basic_string<i8>>::begin(str_),
            <basic_string<i8>>::end(str_),
            LtrimClosure { _empty: 0 },
        )),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LtrimClosure {
    pub _empty: u8,
}

impl LtrimClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ch: u8) -> bool { isspace(ch as i32) == 0 }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, ch: u8) -> bool;
}

impl Call for LtrimClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ch: u8) -> bool { LtrimClosure::call(this, ch) }
}

/// inplace right trim
#[inline]
pub unsafe fn rtrim(str_: *mut basic_string<i8>) {
    <basic_string<i8>>::erase_with_last(
        str_,
        __wrap_iter::<*const i8>::from_ptr(
            find_if::<reverse_iterator<__wrap_iter<*mut i8>>, RtrimClosure, 0>(
                <basic_string<i8>>::rbegin(str_),
                <basic_string<i8>>::rend(str_),
                RtrimClosure { _empty: 0 },
            )
            .base(),
        ),
        __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end(str_)),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RtrimClosure {
    pub _empty: u8,
}

impl RtrimClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ch: u8) -> bool { isspace(ch as i32) == 0 }
}

impl Call for RtrimClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ch: u8) -> bool { RtrimClosure::call(this, ch) }
}

#[inline]
pub unsafe fn trim(ret: *mut basic_string<i8>, str_: *mut basic_string<i8>) {
    ltrim(str_);
    rtrim(str_);
    <basic_string<i8>>::construct_copy(ret, str_);
}

pub unsafe fn compare_texts(
    generated: *const basic_string<i8>,
    expected: *const basic_string<i8>,
    golden_file: *mut path,
    start_line: i32,
) {
    rt::object!(generated_stream = basic_istringstream::construct(generated, ios_base::IN));
    rt::object!(expected_stream = basic_istringstream::construct(expected, ios_base::IN));
    rt::object!(basic_string<i8>, generated_line = <basic_string<i8>>::construct());
    rt::object!(basic_string<i8>, expected_line = <basic_string<i8>>::construct());
    let mut line_number = start_line;
    loop {
        getline(generated_stream as *mut basic_istream, generated_line);
        getline(expected_stream as *mut basic_istream, expected_line);
        if !basic_ios::good(rt::virtual_base_const::<basic_istringstream, basic_ios>(generated_stream, -3))
            && !basic_ios::good(rt::virtual_base_const::<basic_istringstream, basic_ios>(expected_stream, -3))
        {
            return;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(basic_ios::good(rt::virtual_base_const::<
                        basic_istringstream,
                        basic_ios,
                    >(
                        generated_stream, -3
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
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
                            expected_line,
                        ),
                        rt::literal(b"'\n\0"),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(basic_ios::good(rt::virtual_base_const::<
                        basic_istringstream,
                        basic_ios,
                    >(
                        expected_stream, -3
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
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
                            generated_line,
                        ),
                        rt::literal(b"'\n\0"),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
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
            rt::temp!(t, basic_string<i8>);
            trim(t.p(), generated_line);
            t.live();
        }
        {
            rt::temp!(t, basic_string<i8>);
            trim(t.p(), expected_line);
            t.live();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_string_basic_string(
                &raw mut gtest_ar,
                c"expected_line".as_ptr(),
                c"generated_line".as_ptr(),
                expected_line,
                generated_line,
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
        rt::object!(VectorPath, golden_files = collect_golden_files(*GOLDEN_FILE_DIRECTORY.p()));
        check!(!VectorPath::empty(golden_files), c"!golden_files.empty()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeGeneratorInitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HasGoldenFiles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrBytecodeGeneratorInitTestHasGoldenFilesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeGeneratorInitTestHasGoldenFilesTest>>(TestFactoryImplVtable::<BytecodeGeneratorInitTestHasGoldenFilesTest>::new_bytecode_generator_init_test_has_golden_files_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeGeneratorInitTestHasGoldenFilesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTECODE_GENERATOR_INIT_TEST_HAS_GOLDEN_FILES_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(GoldenFile, golden = load_golden_file(WithParamInterface_2::<path>::get_param()));
        for golden_case in rt::each(
            VectorGoldenCase::begin(&raw mut (*golden).cases).__i,
            VectorGoldenCase::end(&raw mut (*golden).cases).__i,
        ) {
            rt::object!(
                basic_string<i8>,
                expectation = <basic_string<i8>>::construct_copy(&raw const (*golden_case).expectation)
            );
            {
                rt::temp!(t, basic_string<i8>);
                trim(t.p(), expectation);
                t.live();
            }
            check!(!<basic_string<i8>>::empty(expectation), c"!expectation.empty()");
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
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<BytecodeGeneratorTest, path>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"BytecodeGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            151,
                        );
                        t_2.live()
                    },
                ),
                c"BytecodeGeneratorTest".as_ptr(),
                c"ExpectationNonEmpty".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, path>>())
                        as *mut TestMetaFactoryVtable<Self, path>,
                    TestMetaFactoryVtable::<Self, path>::new(),
                ) as *mut TestMetaFactoryBase<path>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        151,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeGeneratorTest::construct(this as *mut BytecodeGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const BYTECODE_GENERATOR_TEST_EXPECTATION_NON_EMPTY_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<path>>,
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
        slots: WithParamInterface::<path> {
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
        rt::object!(GoldenFile, golden = load_golden_file(WithParamInterface_2::<path>::get_param()));
        BytecodeExpectationsPrinter::set_options(
            BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest),
            &raw const (*golden).header,
        );
        for golden_case in rt::each(
            VectorGoldenCase::begin(&raw mut (*golden).cases).__i,
            VectorGoldenCase::end(&raw mut (*golden).cases).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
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
                        path::construct_copy(t_3.p(), WithParamInterface_2::<path>::get_param());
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
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<BytecodeGeneratorTest, path>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_generator_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"BytecodeGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            160,
                        );
                        t_2.live()
                    },
                ),
                c"BytecodeGeneratorTest".as_ptr(),
                c"CompilationMatchesExpectation".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, path>>())
                        as *mut TestMetaFactoryVtable<Self, path>,
                    TestMetaFactoryVtable::<Self, path>::new(),
                ) as *mut TestMetaFactoryBase<path>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        160,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeGeneratorTest::construct(this as *mut BytecodeGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const BYTECODE_GENERATOR_TEST_COMPILATION_MATCHES_EXPECTATION_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<path>>,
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
        slots: WithParamInterface::<path> {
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
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<path>,
) {
    // A CHECK_EQ here breaks the macro expansion somehow.
    if always_false() {
        // Run the BytecodeGeneratorTest for each golden file
        // in the golden file directory.
        // Print the golden file's filename, without the
        // extension, as the test value.
        test_not_empty::<GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_2>(
            &GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_2 { _empty: 0 },
        );
        let mut t = rt::room!(TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure);
        {
            rt::temp!(t_2, VectorPath);
            rt::temp!(t_3, ParamGenerator<path>);
            values_in_vector::<path, VectorPath, __wrap_iter<*const path>>(t_3.p(), {
                collect_golden_files(t_2.p(), *GOLDEN_FILE_DIRECTORY.p());
                t_2.live()
            });
            make_tuple_path(
                &raw mut t,
                t_3.live(),
                &mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure { _empty: 0 },
            );
        }
        let _t = rt::guard(&raw mut t);
    }
    GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_3::call(
        ret,
        &GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_3 { _empty: 0 },
        info,
    );
}

pub unsafe fn gtest_all_golden_bytecode_generator_test_eval_generator_(ret: *mut ParamGenerator<path>) {
    // Run the BytecodeGeneratorTest for each golden file
    // in the golden file directory.
    {
        rt::temp!(t, VectorPath);
        collect_golden_files(t.p(), *GOLDEN_FILE_DIRECTORY.p());
        values_in_vector::<path, VectorPath, __wrap_iter<*const path>>(ret, t.live());
    }
}

pub static GTEST_ALL_GOLDEN_BYTECODE_GENERATOR_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_all_golden_bytecode_generator_test_dummy() {
    *GTEST_ALL_GOLDEN_BYTECODE_GENERATOR_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<BytecodeGeneratorTest, path>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_bytecode_generator_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"BytecodeGeneratorTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        182,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(t_4.p(), c"AllGolden".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_all_golden_bytecode_generator_test_eval_generator_),
            Some(gtest_all_golden_bytecode_generator_test_eval_generate_name_),
            c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
            182,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure {
    pub _empty: u8,
}

impl GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure_3 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, info: *const TestParamInfo<path>) {
        rt::object!(file = path::construct_copy(&raw const (*info).param));
        // A CHECK_EQ here breaks the macro expansion somehow.
        rt::check!(
            !{
                rt::temp!(t, path);
                rt::temp!(t_2, basic_string<i8>);
                path::string(t_2.p(), {
                    path::extension(t.p(), file);
                    t.live()
                });
                !!!eq_str(t_2.live(), c".golden".as_ptr())
            },
            v8_fatal,
            c"\".golden\" == file.extension().string()"
        );
        {
            rt::temp!(t, path);
            path::stem(t.p(), file);
            path::string(ret, t.live());
        }
        return;
    }
}
