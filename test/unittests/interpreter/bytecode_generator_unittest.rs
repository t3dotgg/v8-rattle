// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-generator-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0f28};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_GoldenCase, vector_path};
use crate::lib::ctype::isspace;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_ParamGenerator_path_Lambda;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::unittests::copies::lib::__algorithm::find_if::{find_if___wrap_iter_i8_ptr_Lambda, find_if_ea40};
use crate::test_::unittests::copies::lib::tuple::make_tuple_ParamGenerator_path_Lambda;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::{
    BytecodeExpectationsHeaderOptions, BytecodeExpectationsParser, CollectGoldenFiles,
};
use crate::test_::unittests::interpreter::bytecode_expectations_printer::BytecodeExpectationsPrinter;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::ValuesIn_vector_path;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestNotEmpty, TestParamInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest {
    pub base_TestWithContext: WithContextMixin<TestWithIsolate>,
    pub base_WithParamInterface_path: WithParamInterface<path>,
    pub printer_: BytecodeExpectationsPrinter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorTest),
    pub delete: unsafe fn(*mut BytecodeGeneratorTest),
    pub SetUp: unsafe fn(*mut BytecodeGeneratorTest),
    pub TearDown: unsafe fn(*mut BytecodeGeneratorTest),
    pub TestBody: unsafe fn(*mut BytecodeGeneratorTest),
    pub Setup: unsafe fn(*mut BytecodeGeneratorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeGeneratorTest_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorTest_vtable>,
    rt::VTable<WithParamInterface_vtable<path>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGeneratorTest_vtable {
            destroy: BytecodeGeneratorTest::dtor,
            delete: |p0| unsafe {
                BytecodeGeneratorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeGeneratorTest, base_WithParamInterface_path) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<path> {
            destroy: |p0| unsafe {
                BytecodeGeneratorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGeneratorTest, base_WithParamInterface_path))
                        as *mut BytecodeGeneratorTest,
                )
            },
            delete: |p0| unsafe {
                BytecodeGeneratorTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGeneratorTest, base_WithParamInterface_path))
                        as *mut BytecodeGeneratorTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGeneratorTest, base_WithParamInterface_path))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl BytecodeGeneratorTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BytecodeGeneratorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_path.vptr =
            &raw const BytecodeGeneratorTest_VTABLE.0.1.slots as *const rt::Table;
        BytecodeExpectationsPrinter::dtor(&raw mut (*this).printer_);
        WithParamInterface::<path>::testing_dtor_558e7(&raw mut (*this).base_WithParamInterface_path);
        WithContextMixin::<TestWithIsolate>::v8_dtor_59c8f(this as *mut WithContextMixin<TestWithIsolate>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithIsolate>::v8_ctor_6507f(this as *mut WithContextMixin<TestWithIsolate>);
        (*this).base_WithParamInterface_path = WithParamInterface::<path>::testing_new_bc44a();
        *(this as *mut *const rt::Table) = &raw const BytecodeGeneratorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_path.vptr =
            &raw const BytecodeGeneratorTest_VTABLE.0.1.slots as *const rt::Table;
        BytecodeExpectationsPrinter::ctor(
            &raw mut (*this).printer_,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).enable_lazy_source_positions, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).flush_bytecode, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).function_context_cells, false);
    }

    #[inline]
    pub unsafe fn printer(this: *mut Self) -> *mut BytecodeExpectationsPrinter { &raw mut (*this).printer_ }
}

pub static kGoldenFileDirectory: rt::Global<*const i8> =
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
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).snippet, &raw mut (*p1).snippet);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).expectation, &raw mut (*p1).expectation);
        (*this).line = (*p1).line;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).expectation);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).snippet);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoldenFile {
    pub header: BytecodeExpectationsHeaderOptions,
    pub cases: vector_GoldenCase,
}

impl rt::Destroy for GoldenFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut GoldenFile) { GoldenFile::dtor(this) }
}

impl GoldenFile {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeExpectationsHeaderOptions::ctor(&raw mut (*this).header);
        (*this).cases = vector_GoldenCase::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_GoldenCase::__Cr_dtor_c1987(&raw mut (*this).cases);
        BytecodeExpectationsHeaderOptions::dtor(&raw mut (*this).header);
    }
}

pub unsafe fn LoadGoldenFile(ret: *mut GoldenFile, golden_path: *const path) {
    GoldenFile::ctor(ret);
    let _ret = rt::guard(ret);
    rt::local!(file, ifstream);
    ifstream::ctor_path_void(file, golden_path, ios_base::in_);
    let _file = rt::guard(file);
    rt::check!(ifstream::is_open(file), V8_Fatal, c"file.is_open()");
    let mut parser = BytecodeExpectationsParser::new(file as *mut istream);
    {
        rt::temp!(t_1, BytecodeExpectationsHeaderOptions);
        BytecodeExpectationsParser::ParseHeader(t_1.p(), &raw mut parser);
        BytecodeExpectationsHeaderOptions::interpreter_op_assign_BytecodeExpectationsHeaderOptions_ref_a922f(
            &raw mut (*ret).header,
            t_1.live(),
        );
    }
    rt::local!(snippet, basic_string<i8>);
    <basic_string<i8>>::ctor(snippet);
    let _snippet = rt::guard(snippet);
    let mut line: i32 = 0;
    while BytecodeExpectationsParser::ReadNextSnippet(&raw mut parser, snippet, &raw mut line) {
        rt::local!(expected, basic_string<i8>);
        BytecodeExpectationsParser::ReadToNextSeparator(expected, &raw mut parser);
        let _expected = rt::guard(expected);
        vector_GoldenCase::emplace_back_string_ref_string_ref_i32_ref(
            &raw mut (*ret).cases,
            snippet,
            expected,
            &raw mut line,
        );
    }
    core::mem::forget(_ret);
}

pub unsafe fn BuildActual(
    ret: *mut basic_string<i8>,
    printer: *const BytecodeExpectationsPrinter,
    golden_case: *const GoldenCase,
) {
    rt::local!(actual_stream, ostringstream);
    ostringstream::ctor(actual_stream);
    let _actual_stream = rt::guard(actual_stream);
    BytecodeExpectationsPrinter::PrintExpectation(
        printer,
        actual_stream as *mut ostream,
        &raw const (*golden_case).snippet,
    );
    ostringstream::str__const(ret, actual_stream);
}

pub unsafe fn BuildExpected(
    ret: *mut basic_string<i8>,
    printer: *const BytecodeExpectationsPrinter,
    golden_case: *const GoldenCase,
) {
    rt::local!(expected_stream, ostringstream);
    ostringstream::ctor(expected_stream);
    let _expected_stream = rt::guard(expected_stream);
    BytecodeExpectationsPrinter::PrintCodeSnippet(
        printer,
        expected_stream as *mut ostream,
        &raw const (*golden_case).snippet,
    );
    op_shl_i8_char_traits_i8_allocator_i8(expected_stream as *mut ostream, &raw const (*golden_case).expectation);
    ostringstream::str__const(ret, expected_stream);
}

/// inplace left trim
#[inline]
pub unsafe fn ltrim(str_: *mut basic_string<i8>) {
    <basic_string<i8>>::erase___wrap_iter_const_i8_ptr(
        str_,
        __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::__Cr_begin_97e26(str_)),
        __wrap_iter::<*const i8>::new_T_56(find_if___wrap_iter_i8_ptr_Lambda(
            <basic_string<i8>>::__Cr_begin_97e26(str_),
            <basic_string<i8>>::end(str_),
            ltrim_Lambda { _empty: 0 },
        )),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ltrim_Lambda {
    pub _empty: u8,
}

impl ltrim_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ch: u8) -> bool { isspace(ch as i32) == 0 }
}

/// inplace right trim
#[inline]
pub unsafe fn rtrim(str_: *mut basic_string<i8>) {
    <basic_string<i8>>::erase___wrap_iter_const_i8_ptr(
        str_,
        __wrap_iter::<*const i8>::new_T_56(
            find_if_ea40(<basic_string<i8>>::rbegin(str_), <basic_string<i8>>::rend(str_), rtrim_Lambda { _empty: 0 })
                .base(),
        ),
        __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end(str_)),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct rtrim_Lambda {
    pub _empty: u8,
}

impl rtrim_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ch: u8) -> bool { isspace(ch as i32) == 0 }
}

#[inline]
pub unsafe fn trim(ret: *mut basic_string<i8>, str_: *mut basic_string<i8>) {
    ltrim(str_);
    rtrim(str_);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, str_);
}

pub unsafe fn CompareTexts(
    generated: *const basic_string<i8>,
    expected: *const basic_string<i8>,
    golden_file: *mut path,
    start_line: i32,
) {
    rt::local!(generated_stream, istringstream);
    istringstream::__Cr_ctor_string_ref_u32_1dc80(generated_stream, generated, ios_base::in_);
    let _generated_stream = rt::guard(generated_stream);
    rt::local!(expected_stream, istringstream);
    istringstream::__Cr_ctor_string_ref_u32_1dc80(expected_stream, expected, ios_base::in_);
    let _expected_stream = rt::guard(expected_stream);
    rt::local!(generated_line, basic_string<i8>);
    <basic_string<i8>>::ctor(generated_line);
    let _generated_line = rt::guard(generated_line);
    rt::local!(expected_line, basic_string<i8>);
    <basic_string<i8>>::ctor(expected_line);
    let _expected_line = rt::guard(expected_line);
    let mut line_number = start_line;
    loop {
        getline_i8_char_traits_i8_allocator_i8(generated_stream as *mut istream, generated_line);
        getline_i8_char_traits_i8_allocator_i8(expected_stream as *mut istream, expected_line);
        if !ios::good(rt::virtual_base_const::<istringstream, ios>(generated_stream, -3))
            && !ios::good(rt::virtual_base_const::<istringstream, ios>(expected_stream, -3))
        {
            return;
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ios::good(rt::virtual_base_const::<istringstream, ios>(
                    generated_stream,
                    -3,
                ))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_i8_array_ref::<3>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<14>(
                                Message::op_shl_i8_array_ref::<2>(
                                    Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<37>(
                                            t_1.live(),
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
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"generated_stream.good()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ios::good(rt::virtual_base_const::<istringstream, ios>(
                    expected_stream,
                    -3,
                ))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = Message::op_shl_i8_array_ref::<3>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<15>(
                                Message::op_shl_i8_array_ref::<2>(
                                    Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<38>(
                                            t_5.live(),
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
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected_stream.good()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            rt::temp!(t_9, basic_string<i8>);
            trim(t_9.p(), generated_line);
            t_9.live();
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            trim(t_10.p(), expected_line);
            t_10.live();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_string(
                &raw mut gtest_ar,
                c"expected_line".as_ptr(),
                c"generated_line".as_ptr(),
                expected_line,
                generated_line,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = Message::op_shl_i8_array_ref::<2>(
                        Message::op_shl_i32(
                            Message::op_shl_i8_array_ref::<2>(
                                Message::op_shl_path(
                                    Message::op_shl_i8_array_ref::<18>(
                                        t_11.live(),
                                        rt::literal(b"Inputs differ at \0"),
                                    ),
                                    golden_file,
                                ),
                                rt::literal(b":\0"),
                            ),
                            line_number,
                        ),
                        rt::literal(b"\n\0"),
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        line_number = line_number.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorInitTest_HasGoldenFiles_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorInitTest_HasGoldenFiles_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorInitTest_HasGoldenFiles_Test),
    pub delete: unsafe fn(*mut BytecodeGeneratorInitTest_HasGoldenFiles_Test),
    pub SetUp: unsafe fn(*mut BytecodeGeneratorInitTest_HasGoldenFiles_Test),
    pub TearDown: unsafe fn(*mut BytecodeGeneratorInitTest_HasGoldenFiles_Test),
    pub TestBody: unsafe fn(*mut BytecodeGeneratorInitTest_HasGoldenFiles_Test),
    pub Setup: unsafe fn(*mut BytecodeGeneratorInitTest_HasGoldenFiles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeGeneratorInitTest_HasGoldenFiles_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorInitTest_HasGoldenFiles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGeneratorInitTest_HasGoldenFiles_Test_vtable {
        destroy: BytecodeGeneratorInitTest_HasGoldenFiles_Test::dtor,
        delete: |p0| unsafe {
            BytecodeGeneratorInitTest_HasGoldenFiles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeGeneratorInitTest_HasGoldenFiles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeGeneratorInitTest_HasGoldenFiles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const BytecodeGeneratorInitTest_HasGoldenFiles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(golden_files, vector_path);
        CollectGoldenFiles(golden_files, *kGoldenFileDirectory.p());
        let _golden_files = rt::guard(golden_files);
        rt::check!(!vector_path::empty(golden_files), V8_Fatal, c"!golden_files.empty()");
    }
}

pub static BytecodeGeneratorInitTest_HasGoldenFiles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeGeneratorInitTest_HasGoldenFiles_Test_test_info_() {
    *BytecodeGeneratorInitTest_HasGoldenFiles_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f28);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeGeneratorInitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasGoldenFiles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_0f28::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeGeneratorInitTest_HasGoldenFiles_Test>>(
                    TestFactoryImpl::<BytecodeGeneratorInitTest_HasGoldenFiles_Test>::internal_new_f01ac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeGeneratorInitTest_HasGoldenFiles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest_ExpectationNonEmpty_Test {
    pub base: BytecodeGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest_ExpectationNonEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorTest_ExpectationNonEmpty_Test),
    pub delete: unsafe fn(*mut BytecodeGeneratorTest_ExpectationNonEmpty_Test),
    pub SetUp: unsafe fn(*mut BytecodeGeneratorTest_ExpectationNonEmpty_Test),
    pub TearDown: unsafe fn(*mut BytecodeGeneratorTest_ExpectationNonEmpty_Test),
    pub TestBody: unsafe fn(*mut BytecodeGeneratorTest_ExpectationNonEmpty_Test),
    pub Setup:
        unsafe fn(*mut BytecodeGeneratorTest_ExpectationNonEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeGeneratorTest_ExpectationNonEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorTest_ExpectationNonEmpty_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<path>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: BytecodeGeneratorTest_ExpectationNonEmpty_Test_vtable {
                destroy: BytecodeGeneratorTest_ExpectationNonEmpty_Test::dtor,
                delete: |p0| unsafe {
                    BytecodeGeneratorTest_ExpectationNonEmpty_Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: BytecodeGeneratorTest_ExpectationNonEmpty_Test::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                BytecodeGeneratorTest_ExpectationNonEmpty_Test,
                base.base_WithParamInterface_path
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<path> {
                destroy: |p0| unsafe {
                    BytecodeGeneratorTest_ExpectationNonEmpty_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        BytecodeGeneratorTest_ExpectationNonEmpty_Test,
                        base.base_WithParamInterface_path
                    ))
                        as *mut BytecodeGeneratorTest_ExpectationNonEmpty_Test)
                },
                delete: |p0| unsafe {
                    BytecodeGeneratorTest_ExpectationNonEmpty_Test::dtor((p0 as *mut u8).sub(offset_of!(
                        BytecodeGeneratorTest_ExpectationNonEmpty_Test,
                        base.base_WithParamInterface_path
                    ))
                        as *mut BytecodeGeneratorTest_ExpectationNonEmpty_Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        BytecodeGeneratorTest_ExpectationNonEmpty_Test,
                        base.base_WithParamInterface_path
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl BytecodeGeneratorTest_ExpectationNonEmpty_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::AddTestPattern_TestMetaFactoryBase_path_ptr(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_BytecodeGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"BytecodeGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, path>>()) as *mut TestMetaFactory<Self, path>,
                    TestMetaFactory::<Self, path>::internal_new_5f58e(),
                ) as *mut TestMetaFactoryBase<path>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeGeneratorTest::ctor(this as *mut BytecodeGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeGeneratorTest_ExpectationNonEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_path.vptr =
            &raw const BytecodeGeneratorTest_ExpectationNonEmpty_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(golden, GoldenFile);
        LoadGoldenFile(golden, WithParamInterface::<path>::testing_GetParam_b2c23());
        let _golden = rt::guard(golden);
        for golden_case in rt::each(
            vector_GoldenCase::begin(&raw mut (*golden).cases).__i_,
            vector_GoldenCase::end(&raw mut (*golden).cases).__i_,
        ) {
            rt::local!(expectation, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(expectation, &raw const (*golden_case).expectation);
            let _expectation = rt::guard(expectation);
            {
                rt::temp!(t_1, basic_string<i8>);
                trim(t_1.p(), expectation);
                t_1.live();
            }
            rt::check!(!<basic_string<i8>>::__Cr_empty_const_672c8(expectation), V8_Fatal, c"!expectation.empty()");
        }
    }
}

pub static BytecodeGeneratorTest_ExpectationNonEmpty_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_BytecodeGeneratorTest_ExpectationNonEmpty_Test_gtest_registering_dummy_() {
    *BytecodeGeneratorTest_ExpectationNonEmpty_Test_gtest_registering_dummy_.p() =
        BytecodeGeneratorTest_ExpectationNonEmpty_Test::AddToRegistry();
}

impl BytecodeGeneratorTest_ExpectationNonEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeGeneratorTest::dtor(this as *mut BytecodeGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest_CompilationMatchesExpectation_Test {
    pub base: BytecodeGeneratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorTest_CompilationMatchesExpectation_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test),
    pub delete: unsafe fn(*mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test),
    pub SetUp: unsafe fn(*mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test),
    pub TearDown: unsafe fn(*mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test),
    pub TestBody: unsafe fn(*mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test),
    pub Setup: unsafe fn(
        *mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeGeneratorTest_CompilationMatchesExpectation_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorTest_CompilationMatchesExpectation_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<path>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGeneratorTest_CompilationMatchesExpectation_Test_vtable {
            destroy: BytecodeGeneratorTest_CompilationMatchesExpectation_Test::dtor,
            delete: |p0| unsafe {
                BytecodeGeneratorTest_CompilationMatchesExpectation_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BytecodeGeneratorTest_CompilationMatchesExpectation_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            BytecodeGeneratorTest_CompilationMatchesExpectation_Test,
            base.base_WithParamInterface_path
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<path> {
            destroy: |p0| unsafe {
                BytecodeGeneratorTest_CompilationMatchesExpectation_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeGeneratorTest_CompilationMatchesExpectation_Test,
                    base.base_WithParamInterface_path
                ))
                    as *mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test)
            },
            delete: |p0| unsafe {
                BytecodeGeneratorTest_CompilationMatchesExpectation_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    BytecodeGeneratorTest_CompilationMatchesExpectation_Test,
                    base.base_WithParamInterface_path
                ))
                    as *mut BytecodeGeneratorTest_CompilationMatchesExpectation_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    BytecodeGeneratorTest_CompilationMatchesExpectation_Test,
                    base.base_WithParamInterface_path
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl BytecodeGeneratorTest_CompilationMatchesExpectation_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::AddTestPattern_TestMetaFactoryBase_path_ptr(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_BytecodeGeneratorTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"BytecodeGeneratorTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                <basic_string<i8>>::ctor_0(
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
                    rt::operator_new(size_of::<TestMetaFactory<Self, path>>()) as *mut TestMetaFactory<Self, path>,
                    TestMetaFactory::<Self, path>::internal_new_dd321(),
                ) as *mut TestMetaFactoryBase<path>,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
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
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeGeneratorTest::ctor(this as *mut BytecodeGeneratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeGeneratorTest_CompilationMatchesExpectation_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_path.vptr =
            &raw const BytecodeGeneratorTest_CompilationMatchesExpectation_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(golden, GoldenFile);
        LoadGoldenFile(golden, WithParamInterface::<path>::testing_GetParam_b2c23());
        let _golden = rt::guard(golden);
        BytecodeExpectationsPrinter::set_options(
            BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest),
            &raw const (*golden).header,
        );
        for golden_case in rt::each(
            vector_GoldenCase::begin(&raw mut (*golden).cases).__i_,
            vector_GoldenCase::end(&raw mut (*golden).cases).__i_,
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, path);
                BuildActual(t_1.p(), BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest), golden_case);
                CompareTexts(
                    t_1.live(),
                    {
                        BuildExpected(
                            t_2.p(),
                            BytecodeGeneratorTest::printer(this as *mut BytecodeGeneratorTest),
                            golden_case,
                        );
                        t_2.live()
                    },
                    {
                        path::filesystem_ctor_path_ref_0a18a(
                            t_3.p(),
                            WithParamInterface::<path>::testing_GetParam_b2c23(),
                        );
                        t_3.live()
                    },
                    (*golden_case).line,
                );
            }
        }
    }
}

pub static BytecodeGeneratorTest_CompilationMatchesExpectation_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_BytecodeGeneratorTest_CompilationMatchesExpectation_Test_gtest_registering_dummy_() {
    *BytecodeGeneratorTest_CompilationMatchesExpectation_Test_gtest_registering_dummy_.p() =
        BytecodeGeneratorTest_CompilationMatchesExpectation_Test::AddToRegistry();
}

impl BytecodeGeneratorTest_CompilationMatchesExpectation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeGeneratorTest::dtor(this as *mut BytecodeGeneratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_ad069 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d6b3f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d8620 {
    pub _empty: u8,
}

pub unsafe fn gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<path>,
) {
    // A CHECK_EQ here breaks the macro expansion somehow.
    if AlwaysFalse() {
        // Run the BytecodeGeneratorTest for each golden file
        // in the golden file directory.
        // Print the golden file's filename, without the
        // extension, as the test value.
        TestNotEmpty::<interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d6b3f>(
            &interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d6b3f { _empty: 0 },
        );
        let mut t = rt::room!(tuple_ParamGenerator_path_Lambda);
        {
            rt::temp!(t_2, vector_path);
            rt::temp!(t_1, ParamGenerator<path>);
            ValuesIn_vector_path(t_1.p(), {
                CollectGoldenFiles(t_2.p(), *kGoldenFileDirectory.p());
                t_2.live()
            });
            make_tuple_ParamGenerator_path_Lambda(
                &raw mut t,
                t_1.live(),
                &mut interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_d8620 { _empty: 0 },
            );
        }
        let _t = rt::guard(&raw mut t);
    }
    interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_ad069::call(
        ret,
        &interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_ad069 { _empty: 0 },
        info,
    );
}

impl interpreter_gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName__Lambda_170_ad069 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, info: *const TestParamInfo<path>) {
        rt::local!(file, path);
        path::filesystem_ctor_path_ref_0a18a(file, &raw const (*info).param);
        let _file = rt::guard(file);
        // A CHECK_EQ here breaks the macro expansion somehow.
        rt::check!(
            !{
                rt::temp!(t_2, path);
                rt::temp!(t_1, basic_string<i8>);
                path::string(t_1.p(), {
                    path::extension(t_2.p(), file);
                    t_2.live()
                });
                !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), c".golden".as_ptr())
            },
            V8_Fatal,
            c"\".golden\" == file.extension().string()"
        );
        {
            rt::temp!(t_3, path);
            path::stem(t_3.p(), file);
            path::string(ret, t_3.live());
        }
    }
}

pub unsafe fn gtest_AllGoldenBytecodeGeneratorTest_EvalGenerator_(ret: *mut ParamGenerator<path>) {
    // Run the BytecodeGeneratorTest for each golden file
    // in the golden file directory.
    {
        rt::temp!(t_1, vector_path);
        CollectGoldenFiles(t_1.p(), *kGoldenFileDirectory.p());
        ValuesIn_vector_path(ret, t_1.live());
    }
}

pub static gtest_AllGoldenBytecodeGeneratorTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_AllGoldenBytecodeGeneratorTest_dummy_() {
    *gtest_AllGoldenBytecodeGeneratorTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<BytecodeGeneratorTest, path>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_BytecodeGeneratorTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                <basic_string<i8>>::ctor_0(t_4.p(), c"AllGolden".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_AllGoldenBytecodeGeneratorTest_EvalGenerator_),
            Some(gtest_AllGoldenBytecodeGeneratorTest_EvalGenerateName_),
            c"../../test/unittests/interpreter/bytecode-generator-unittest.cc".as_ptr(),
            182,
        )
    };
}
