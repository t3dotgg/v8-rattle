// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-pages-unittest.cc

use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::undefined;
use crate::include::v8_unwinder::{MemoryRange, RegisterState};
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_if;
use crate::lib::atomic::{AtomicBaseBool, AtomicBaseMemoryRangePtr, AtomicPtr, MEMORY_ORDER_SEQ_CST, atomic};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrCodePagesTestCodePagesCorrectContentsTest, UniquePtrCodePagesTestCodeRangeCorrectContentsTest,
    UniquePtrCodePagesTestLargeCodeObjectTest, UniquePtrCodePagesTestLargeCodeObjectWithSignalHandlerTest,
    UniquePtrCodePagesTestOptimizedCodeWithCodePagesTest, UniquePtrCodePagesTestOptimizedCodeWithCodeRangeTest,
    UniquePtrCodePagesTestSortedTest, UniquePtrU8ArrayU8, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorMemoryRange;
use crate::src::api::api::Utils;
use crate::src::base::logging::check_not_null;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::AllocationSpace;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::libsampler::sampler::Sampler;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::lib::algorithm::is_sorted;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_u32, cmp_helper_gt_i32, cmp_helper_le_i32_i32, cmp_helper_le_usize, cmp_helper_ne_memory_range,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub const HAVE_CODE_PAGES: bool = false;

pub static FOO_SOURCE: rt::Global<*const i8> = rt::Global::new(c"\n  function foo%d(a, b) {\n    let x = a * b;\n    let y = x ^ b;\n    let z = y / a;\n    return x + y - z;\n  };\n  %%PrepareFunctionForOptimization(foo%d);\n  foo%d(1, 2);\n  foo%d(1, 2);\n  %%OptimizeFunctionOnNextCall(foo%d);\n  foo%d(1, 2);\n".as_ptr());

pub unsafe fn get_foo_code(ret: *mut basic_string<i8>, n: i32) {
    let max_size: usize = 512;
    rt::local!(foo_replaced, [i8; 512]);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_i32_i32(&raw mut gtest_ar, c"n".as_ptr(), c"999999".as_ptr(), &raw const n, &999999);
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                    52,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    rt::snprintf(foo_replaced as *mut i8, max_size, *FOO_SOURCE.p(), rt::va!(n, n, n, n, n, n));
    <basic_string<i8>>::construct_with_s(ret, foo_replaced as *const i8, rt::zeroed!(allocator<i8>));
}

pub unsafe fn pages_has_exact_page(pages: *mut VectorMemoryRange, search_page: usize) -> bool {
    let addr = search_page as *mut rt::c_void;
    let it = find_if::<__wrap_iter<*mut MemoryRange>, PagesHasExactPageClosure, 0>(
        VectorMemoryRange::begin(pages),
        VectorMemoryRange::end(pages),
        PagesHasExactPageClosure { addr },
    );
    !eq_wrap_iter::<MemoryRange>(it, VectorMemoryRange::end(pages))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesHasExactPageClosure {
    pub addr: *mut rt::c_void,
}

impl PagesHasExactPageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool { r.start == (*this).addr as *const rt::c_void }
}

impl Call<MemoryRange, bool, 0, (), 0> for PagesHasExactPageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, r: MemoryRange) -> bool { PagesHasExactPageClosure::call(this, r) }
}

pub unsafe fn pages_has_exact_page_with_size(pages: *mut VectorMemoryRange, search_page: usize, size: usize) -> bool {
    let addr = search_page as *mut rt::c_void;
    let it = find_if::<__wrap_iter<*mut MemoryRange>, PagesHasExactPageClosure_2, 0>(
        VectorMemoryRange::begin(pages),
        VectorMemoryRange::end(pages),
        PagesHasExactPageClosure_2 { addr, size },
    );
    !eq_wrap_iter::<MemoryRange>(it, VectorMemoryRange::end(pages))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesHasExactPageClosure_2 {
    pub addr: *mut rt::c_void,
    pub size: usize,
}

impl PagesHasExactPageClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        r.start == (*this).addr as *const rt::c_void && r.length_in_bytes == (*this).size
    }
}

impl Call<MemoryRange, bool, 0, (), 0> for PagesHasExactPageClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, r: MemoryRange) -> bool { PagesHasExactPageClosure_2::call(this, r) }
}

pub unsafe fn pages_contains_range(pages: *mut VectorMemoryRange, search_address: usize, size: usize) -> bool {
    let addr = search_address as *mut u8;
    let it = find_if::<__wrap_iter<*mut MemoryRange>, PagesContainsRangeClosure, 0>(
        VectorMemoryRange::begin(pages),
        VectorMemoryRange::end(pages),
        PagesContainsRangeClosure { addr, size },
    );
    !eq_wrap_iter::<MemoryRange>(it, VectorMemoryRange::end(pages))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesContainsRangeClosure {
    pub addr: *mut u8,
    pub size: usize,
}

impl PagesContainsRangeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        let page_start = r.start as *const u8;
        let page_end = page_start.add(r.length_in_bytes);
        (*this).addr as *const u8 >= page_start && (*this).addr.add((*this).size) as *const u8 <= page_end
    }
}

impl Call<MemoryRange, bool, 0, (), 0> for PagesContainsRangeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, r: MemoryRange) -> bool { PagesContainsRangeClosure::call(this, r) }
}

pub unsafe fn pages_contains_address(pages: *mut VectorMemoryRange, search_address: usize) -> bool {
    pages_contains_range(pages, search_address, 0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestCodeRangeCorrectContentsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestCodeRangeCorrectContentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) {
            return;
        }
        let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let code_region = Heap::code_region(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!(*code_region).is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!code_region.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // We should only have the code range and the embedded code range.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"pages->size()".as_ptr(),
                &2,
                &VectorMemoryRange::size(pages),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(pages_has_exact_page_with_size(
                        pages,
                        (*code_region).begin(),
                        (*code_region).size()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PagesHasExactPage(pages, code_region.begin(), code_region.size())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(pages_has_exact_page_with_size(
                        pages,
                        Isolate::current_embedded_blob_code() as usize,
                        Isolate::current_embedded_blob_code_size() as usize
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->CurrentEmbeddedBlobCode()), i_isolate()->CurrentEmbeddedBlobCodeSize())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        if Isolate::is_short_builtin_calls_enabled(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) {
            // In this case embedded blob code must be included via code_region.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(pages_contains_range(
                            pages,
                            Isolate::embedded_blob_code(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )) as usize,
                            Isolate::embedded_blob_code_size(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )) as usize
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            115,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"PagesContainsRange( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        } else {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(pages_has_exact_page_with_size(
                            pages,
                            Isolate::embedded_blob_code(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )) as usize,
                            Isolate::embedded_blob_code_size(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )) as usize
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            119,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestCodeRangeCorrectContentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeRangeCorrectContents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrCodePagesTestCodeRangeCorrectContentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodePagesTestCodeRangeCorrectContentsTest>>(TestFactoryImplVtable::<CodePagesTestCodeRangeCorrectContentsTest>::new_code_pages_test_code_range_correct_contents_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTestCodeRangeCorrectContentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_PAGES_TEST_CODE_RANGE_CORRECT_CONTENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestCodeRangeCorrectContentsTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestCodeRangeCorrectContentsTest),
    pub delete: unsafe fn(*mut CodePagesTestCodeRangeCorrectContentsTest),
    pub set_up: unsafe fn(*mut CodePagesTestCodeRangeCorrectContentsTest),
    pub tear_down: unsafe fn(*mut CodePagesTestCodeRangeCorrectContentsTest),
    pub test_body: unsafe fn(*mut CodePagesTestCodeRangeCorrectContentsTest),
    pub setup: unsafe fn(*mut CodePagesTestCodeRangeCorrectContentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_CODE_RANGE_CORRECT_CONTENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodePagesTestCodeRangeCorrectContentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTestCodeRangeCorrectContentsTestVtable {
        destroy: CodePagesTestCodeRangeCorrectContentsTest::destroy,
        delete: |p0| unsafe {
            CodePagesTestCodeRangeCorrectContentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodePagesTestCodeRangeCorrectContentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestCodePagesCorrectContentsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestCodePagesCorrectContentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !HAVE_CODE_PAGES {
            return;
        }
        let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        // There might be other pages already.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_u32(
                &raw mut gtest_ar,
                c"pages->size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorMemoryRange::size(pages),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let code_region = Heap::code_region(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*code_region).is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"code_region.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // We should have the embedded code range even when there is no regular code
        // range.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(pages_has_exact_page_with_size(
                        pages,
                        Isolate::embedded_blob_code(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )) as usize,
                        Isolate::embedded_blob_code_size(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )) as usize
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_code_pages_correct_contents_test_test_info() {
    *CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestCodePagesCorrectContentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodePagesCorrectContents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrCodePagesTestCodePagesCorrectContentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodePagesTestCodePagesCorrectContentsTest>>(TestFactoryImplVtable::<CodePagesTestCodePagesCorrectContentsTest>::new_code_pages_test_code_pages_correct_contents_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTestCodePagesCorrectContentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestCodePagesCorrectContentsTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestCodePagesCorrectContentsTest),
    pub delete: unsafe fn(*mut CodePagesTestCodePagesCorrectContentsTest),
    pub set_up: unsafe fn(*mut CodePagesTestCodePagesCorrectContentsTest),
    pub tear_down: unsafe fn(*mut CodePagesTestCodePagesCorrectContentsTest),
    pub test_body: unsafe fn(*mut CodePagesTestCodePagesCorrectContentsTest),
    pub setup: unsafe fn(*mut CodePagesTestCodePagesCorrectContentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodePagesTestCodePagesCorrectContentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTestCodePagesCorrectContentsTestVtable {
        destroy: CodePagesTestCodePagesCorrectContentsTest::destroy,
        delete: |p0| unsafe {
            CodePagesTestCodePagesCorrectContentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodePagesTestCodePagesCorrectContentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestOptimizedCodeWithCodeRangeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestOptimizedCodeWithCodeRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        if !Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(basic_string<i8>, foo_str = get_foo_code(1));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            <basic_string<i8>>::c_str(foo_str),
        );
        let local_foo = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo1".as_ptr(),
            )),
        )));
        let foo = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&raw const local_foo)),
        );
        let code = JSFunction::code(
            foo.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        // We don't produce optimized code when run with --no-turbofan and
        // --no-maglev.
        if !Code::is_optimized_code(code.arrow()) {
            return;
        }
        let foo_code = Code::instruction_stream(code.arrow());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Heap::in_space(
                        Isolate::heap(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        foo_code.base,
                        AllocationSpace::CODE_SPACE
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->heap()->InSpace(foo_code, CODE_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(pages_contains_address(
                        pages,
                        foo_code.base.address()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PagesContainsAddress(pages, foo_code.address())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_optimized_code_with_code_range_test_test_info() {
    *CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestOptimizedCodeWithCodeRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OptimizedCodeWithCodeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrCodePagesTestOptimizedCodeWithCodeRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodePagesTestOptimizedCodeWithCodeRangeTest>>(TestFactoryImplVtable::<CodePagesTestOptimizedCodeWithCodeRangeTest>::new_code_pages_test_optimized_code_with_code_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTestOptimizedCodeWithCodeRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestOptimizedCodeWithCodeRangeTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodeRangeTest),
    pub delete: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodeRangeTest),
    pub set_up: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodeRangeTest),
    pub tear_down: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodeRangeTest),
    pub test_body: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodeRangeTest),
    pub setup: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodeRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodePagesTestOptimizedCodeWithCodeRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTestOptimizedCodeWithCodeRangeTestVtable {
        destroy: CodePagesTestOptimizedCodeWithCodeRangeTest::destroy,
        delete: |p0| unsafe {
            CodePagesTestOptimizedCodeWithCodeRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodePagesTestOptimizedCodeWithCodeRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestOptimizedCodeWithCodePagesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestOptimizedCodeWithCodePagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !HAVE_CODE_PAGES {
            return;
        }
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let mut created_page: *const rt::c_void = std::ptr::null::<rt::c_void>();
        let mut num_foos_created: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let mut num_code_pages: usize = 0;
            let mut initial_num_code_pages: usize = 0;
            // Keep generating new code until a new code page is added to the list.
            for n in 0..999999i32 {
                // Compile and optimize the code and get a reference to it.
                rt::object!(basic_string<i8>, foo_str = get_foo_code(n));
                rt::local!(foo_name, [i8; 10]);
                rt::snprintf(foo_name as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(n));
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, <basic_string<i8>>::c_str(foo_str));
                let local_foo = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )))),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        foo_name as *const i8,
                    )),
                )));
                let foo = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
                    Utils::open_direct_handle_function(Local::<Function>::deref(&raw const local_foo)),
                );
                // If there is baseline code, check that it's only due to
                // --always-sparkplug (if this check fails, we'll have to re-think this
                // test).
                if SharedFunctionInfo::has_baseline_code(JSFunction::shared(foo.arrow().arrow().arrow()).arrow()) {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool_flag_value_ref(
                                    (*V8_FLAGS.p()).always_sparkplug
                                ),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                        __size: 51,
                                        _of: std::marker::PhantomData,
                                    },
                                    200,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"v8_flags.always_sparkplug".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    return;
                }
                let code = JSFunction::code(
                    foo.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    )),
                );
                // We don't produce optimized code when run with --no-turbofan and
                // --no-maglev.
                if !Code::is_optimized_code(code.arrow()) {
                    return;
                }
                let foo_code = Code::instruction_stream(code.arrow());
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Heap::in_space(
                                Isolate::heap(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                )),
                                foo_code.base,
                                AllocationSpace::CODE_SPACE
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                209,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpace(foo_code, CODE_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                // Check that the generated code ended up in one of the code pages
                // returned by get_code_pages().
                let foo_code_ptr = foo_code.base.address() as *mut u8;
                let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ));
                // Wait until after we have created the first function to take the initial
                // number of pages so that this test isn't brittle to irrelevant
                // implementation details.
                if n == 0 {
                    initial_num_code_pages = VectorMemoryRange::size(pages);
                }
                num_code_pages = VectorMemoryRange::size(pages);
                // Check that the code object was allocation on any of the pages returned
                // by get_code_pages().
                let it = find_if::<
                    __wrap_iter<*mut MemoryRange>,
                    CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure,
                    0,
                >(
                    VectorMemoryRange::begin(pages),
                    VectorMemoryRange::end(pages),
                    CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure { foo_code_ptr },
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_memory_range(
                        &raw mut gtest_ar,
                        c"it".as_ptr(),
                        c"pages->end()".as_ptr(),
                        &raw const it,
                        &VectorMemoryRange::end(pages),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                233,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                // Store the page that was created just for our functions - we expect it
                // to be removed later.
                if num_code_pages > initial_num_code_pages {
                    created_page = (*it.arrow()).start;
                    num_foos_created = n + 1;
                    break;
                }
            }
            check_not_null!(created_page, c"(created_page) != nullptr");
        }
        // Now delete all our foos and force a GC and check that the page is removed
        // from the list.
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            for n in 0..num_foos_created {
                rt::local!(foo_name, [i8; 10]);
                rt::snprintf(foo_name as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(n));
                Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )))),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        foo_name as *const i8,
                    )),
                    Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    ))),
                )
                .check();
            }
        }
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                )
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        }
        let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let it =
            find_if::<__wrap_iter<*mut MemoryRange>, CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure_2, 0>(
                VectorMemoryRange::begin(pages),
                VectorMemoryRange::end(pages),
                CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure_2 { created_page },
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*mut MemoryRange>, __wrap_iter<*mut MemoryRange>>(
                &raw mut gtest_ar,
                c"it".as_ptr(),
                c"pages->end()".as_ptr(),
                &raw const it,
                &VectorMemoryRange::end(pages),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_optimized_code_with_code_pages_test_test_info() {
    *CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestOptimizedCodeWithCodePagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OptimizedCodeWithCodePages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrCodePagesTestOptimizedCodeWithCodePagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodePagesTestOptimizedCodeWithCodePagesTest>>(TestFactoryImplVtable::<CodePagesTestOptimizedCodeWithCodePagesTest>::new_code_pages_test_optimized_code_with_code_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure {
    pub foo_code_ptr: *mut u8,
}

impl CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        let page_start = r.start as *const u8;
        let page_end = page_start.add(r.length_in_bytes);
        (*this).foo_code_ptr as *const u8 >= page_start && ((*this).foo_code_ptr as *const u8) < page_end
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure_2 {
    pub created_page: *const rt::c_void,
}

impl CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool { r.start == (*this).created_page }
}

impl CodePagesTestOptimizedCodeWithCodePagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestOptimizedCodeWithCodePagesTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodePagesTest),
    pub delete: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodePagesTest),
    pub set_up: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodePagesTest),
    pub tear_down: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodePagesTest),
    pub test_body: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodePagesTest),
    pub setup: unsafe fn(*mut CodePagesTestOptimizedCodeWithCodePagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<CodePagesTestOptimizedCodeWithCodePagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTestOptimizedCodeWithCodePagesTestVtable {
        destroy: CodePagesTestOptimizedCodeWithCodePagesTest::destroy,
        delete: |p0| unsafe {
            CodePagesTestOptimizedCodeWithCodePagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodePagesTestOptimizedCodeWithCodePagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call<MemoryRange, bool, 0, (), 0> for CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure::call(this, r)
    }
}

impl Call<MemoryRange, bool, 0, (), 0> for CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        CodePagesTestOptimizedCodeWithCodePagesTestTestBodyClosure_2::call(this, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestLargeCodeObjectTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestLargeCodeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        if !Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) && !HAVE_CODE_PAGES
        {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"instruction_size".as_ptr(),
                c"MemoryChunkLayout::MaxRegularCodeObjectSize()".as_ptr(),
                &raw const instruction_size,
                &MemoryChunkLayout::max_regular_code_object_size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        let stale_code_address: usize = {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let foo_code: DirectHandle<Code> = {
                rt::local!(
                    t =
                        CodeBuilder::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            &raw const desc,
                            CodeKind::FOR_TESTING
                        )
                );
                DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
            };
            let foo_istream = DirectHandle::<InstructionStream>::with_object(Code::instruction_stream(foo_code.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            foo_istream.deref().base,
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            305,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpace(*foo_istream, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ));
            if Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(pages_contains_address(
                                pages,
                                HeapObject::address(foo_istream.arrow().arrow().arrow() as *const HeapObject)
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                310,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesContainsAddress(pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(pages_has_exact_page(
                                pages,
                                HeapObject::address(foo_istream.arrow().arrow().arrow() as *const HeapObject)
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                312,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesHasExactPage(pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            HeapObject::address(foo_istream.arrow().arrow().arrow() as *const HeapObject)
        };
        // Delete the large code object.
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                )
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!Heap::in_space_slow(
                        Isolate::heap(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        stale_code_address,
                        AllocationSpace::CODE_LO_SPACE
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        326,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!i_isolate()->heap()->InSpaceSlow(stale_code_address, CODE_LO_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Check that it was removed from CodePages.
        let pages = Isolate::get_code_pages(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!pages_has_exact_page(pages, stale_code_address)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!PagesHasExactPage(pages, stale_code_address)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_large_code_object_test_test_info() {
    *CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestLargeCodeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeCodeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrCodePagesTestLargeCodeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodePagesTestLargeCodeObjectTest>>(TestFactoryImplVtable::<CodePagesTestLargeCodeObjectTest>::new_code_pages_test_large_code_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTestLargeCodeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestLargeCodeObjectTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestLargeCodeObjectTest),
    pub delete: unsafe fn(*mut CodePagesTestLargeCodeObjectTest),
    pub set_up: unsafe fn(*mut CodePagesTestLargeCodeObjectTest),
    pub tear_down: unsafe fn(*mut CodePagesTestLargeCodeObjectTest),
    pub test_body: unsafe fn(*mut CodePagesTestLargeCodeObjectTest),
    pub setup: unsafe fn(*mut CodePagesTestLargeCodeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodePagesTestLargeCodeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTestLargeCodeObjectTestVtable {
        destroy: CodePagesTestLargeCodeObjectTest::destroy,
        delete: |p0| unsafe {
            CodePagesTestLargeCodeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodePagesTestLargeCodeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const BUF_SIZE: usize = v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE;

pub static BUF_SIZE_STATIC: rt::Const<usize> = rt::Const::new(BUF_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSender {
    pub base: Sampler,
    pub sample_semaphore: Semaphore,
    pub code_pages_copy: AtomicPtr<*mut MemoryRange>,
}

impl SignalSender {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SIGNAL_SENDER_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::destroy(&raw mut (*this).sample_semaphore);
        Sampler::destroy(this as *mut Sampler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        Sampler::construct(this as *mut Sampler, isolate);
        (*this).base.vptr = &raw const SIGNAL_SENDER_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::construct(&raw mut (*this).sample_semaphore, 0);
        (*this).code_pages_copy = AtomicPtr::<*mut MemoryRange>::from_d(std::ptr::null_mut::<MemoryRange>());
    }

    /// Called during the signal/thread suspension.
    #[inline]
    pub unsafe fn sample_stack(this: *mut Self, regs: *const RegisterState) {
        let code_pages_copy =
            AtomicBaseMemoryRangePtr::load(&raw const (*this).code_pages_copy.base, MEMORY_ORDER_SEQ_CST);
        check_not_null!(code_pages_copy, c"(code_pages_copy) != nullptr");
        let num_pages = v8_isolate::Isolate::copy_code_pages((*this).base.isolate, BUF_SIZE, code_pages_copy);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"num_pages".as_ptr(),
                c"kBufSize".as_ptr(),
                &raw const num_pages,
                BUF_SIZE_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Semaphore::signal(&raw mut (*this).sample_semaphore);
    }

    /// Called on the sampling thread to trigger a sample. Blocks until the sample
    /// is finished.
    #[inline]
    pub unsafe fn sample_into_vector(this: *mut Self, output_buffer: *mut MemoryRange) {
        AtomicBaseMemoryRangePtr::store(&raw mut (*this).code_pages_copy.base, output_buffer, MEMORY_ORDER_SEQ_CST);
        Sampler::do_sample(this as *mut Sampler);
        Semaphore::wait(&raw mut (*this).sample_semaphore);
        AtomicBaseMemoryRangePtr::store(
            &raw mut (*this).code_pages_copy.base,
            std::ptr::null_mut::<MemoryRange>(),
            MEMORY_ORDER_SEQ_CST,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSenderVtable {
    pub destroy: unsafe fn(*mut SignalSender),
    pub delete: unsafe fn(*mut SignalSender),
    pub sample_stack: unsafe fn(*mut SignalSender, *const RegisterState),
}

impl rt::Destroy for SignalSender {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalSender) { SignalSender::destroy(this) }
}

pub static SIGNAL_SENDER_VTABLE: rt::Const<(rt::VTable<SignalSenderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalSenderVtable {
        destroy: SignalSender::destroy,
        delete: |p0| unsafe {
            SignalSender::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sample_stack: SignalSender::sample_stack,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread {
    pub base: Thread,
    pub running: atomic<bool, AtomicBaseBool>,
    pub signal_sender: *mut SignalSender,
    pub code_pages_copy: [MemoryRange; BUF_SIZE],
}

impl SamplingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, signal_sender: *mut SignalSender) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"SamplingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const SAMPLING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).running = atomic::<bool, AtomicBaseBool>::from_d(true);
        (*this).signal_sender = signal_sender;
        rt::construct_array(
            &raw mut (*this).code_pages_copy as *mut MemoryRange,
            rt::len(&raw const (*this).code_pages_copy),
            |e_1| *e_1 = MemoryRange::new(),
        );
    }

    /// Blocks until a sample is taken.
    #[inline]
    pub unsafe fn trigger_sample(this: *mut Self) {
        SignalSender::sample_into_vector((*this).signal_sender, &raw mut (*this).code_pages_copy as *mut MemoryRange);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while AtomicBaseBool::load(&raw const (*this).running.base, MEMORY_ORDER_SEQ_CST) {
            Self::trigger_sample(this);
        }
    }

    /// Called from the main thread. Blocks until a sample is taken. Not
    /// thread-safe so do not call while this thread is running.
    #[inline]
    pub unsafe fn do_synchronous_sample(ret: *mut VectorMemoryRange, isolate: *mut v8_isolate::Isolate) {
        rt::local!(code_pages_copy, [MemoryRange; BUF_SIZE]);
        rt::construct_array(code_pages_copy as *mut MemoryRange, rt::len(code_pages_copy), |e_1| {
            *e_1 = MemoryRange::new()
        });
        let num_pages = v8_isolate::Isolate::copy_code_pages(isolate, BUF_SIZE, code_pages_copy as *mut MemoryRange);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"num_pages".as_ptr(),
                c"kBufSize".as_ptr(),
                &raw const num_pages,
                BUF_SIZE_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VectorMemoryRange::construct_with_first_first::<*mut MemoryRange, *mut MemoryRange>(
            ret,
            code_pages_copy as *mut MemoryRange,
            (code_pages_copy as *mut MemoryRange).add(num_pages),
        );
    }

    #[inline]
    pub unsafe fn stop(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).running.base, false, MEMORY_ORDER_SEQ_CST);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThreadVtable {
    pub destroy: unsafe fn(*mut SamplingThread),
    pub delete: unsafe fn(*mut SamplingThread),
    pub run: unsafe fn(*mut SamplingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SamplingThread),
    pub dispatch: unsafe fn(*mut SamplingThread),
}

impl rt::Destroy for SamplingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingThread) { SamplingThread::destroy(this) }
}

pub static SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<SamplingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplingThreadVtable {
        destroy: SamplingThread::destroy,
        delete: |p0| unsafe {
            SamplingThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SamplingThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestLargeCodeObjectWithSignalHandlerTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestLargeCodeObjectWithSignalHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        if !Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) && !HAVE_CODE_PAGES
        {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"instruction_size".as_ptr(),
                c"MemoryChunkLayout::MaxRegularCodeObjectSize()".as_ptr(),
                &raw const instruction_size,
                &MemoryChunkLayout::max_regular_code_object_size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        rt::object!(
            signal_sender = SignalSender::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        Sampler::start(signal_sender as *mut Sampler);
        // Take an initial sample.
        let mut initial_pages = rt::room!(VectorMemoryRange);
        SamplingThread::do_synchronous_sample(
            &raw mut initial_pages,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
        );
        let _initial_pages = rt::guard(&raw mut initial_pages);
        rt::object!(sampling_thread = SamplingThread::construct(signal_sender));
        Thread::start_synchronously(sampling_thread as *mut Thread);
        let stale_code_address: usize = {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let foo_code: DirectHandle<Code> = {
                rt::local!(
                    t =
                        CodeBuilder::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            &raw const desc,
                            CodeKind::FOR_TESTING
                        )
                );
                DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
            };
            let foo_istream = DirectHandle::<InstructionStream>::with_object(Code::instruction_stream(foo_code.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            foo_istream.deref().base,
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            444,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpace(*foo_istream, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Do a synchronous sample to ensure that we capture the state with the
            // extra code page.
            SamplingThread::stop(sampling_thread);
            Thread::join(sampling_thread as *mut Thread);
            // Check that the page was added.
            let mut pages = rt::room!(VectorMemoryRange);
            SamplingThread::do_synchronous_sample(&raw mut pages, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
            let _pages = rt::guard(&raw mut pages);
            if Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(pages_contains_address(
                                &raw mut pages,
                                HeapObject::address(foo_istream.arrow().arrow().arrow() as *const HeapObject)
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                455,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesContainsAddress(&pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            } else {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(pages_has_exact_page(
                                &raw mut pages,
                                HeapObject::address(foo_istream.arrow().arrow().arrow() as *const HeapObject)
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                457,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesHasExactPage(&pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            HeapObject::address(foo_istream.arrow().arrow().arrow() as *const HeapObject)
        };
        // Start async sampling again to detect threading issues.
        Thread::start_synchronously(sampling_thread as *mut Thread);
        // Delete the large code object.
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                )
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!Heap::in_space_slow(
                        Isolate::heap(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        stale_code_address,
                        AllocationSpace::CODE_LO_SPACE
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!i_isolate()->heap()->InSpaceSlow(stale_code_address, CODE_LO_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        SamplingThread::stop(sampling_thread);
        Thread::join(sampling_thread as *mut Thread);
        let mut pages = rt::room!(VectorMemoryRange);
        SamplingThread::do_synchronous_sample(
            &raw mut pages,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
        );
        let _pages = rt::guard(&raw mut pages);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!pages_has_exact_page(
                        &raw mut pages,
                        stale_code_address
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!PagesHasExactPage(&pages, stale_code_address)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Sampler::stop(signal_sender as *mut Sampler);
    }
}

pub static CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_pages_test_large_code_object_with_signal_handler_test_test_info() {
    *CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestLargeCodeObjectWithSignalHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeCodeObjectWithSignalHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                395,
            ),
            UniquePtrCodePagesTestLargeCodeObjectWithSignalHandlerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodePagesTestLargeCodeObjectWithSignalHandlerTest>>(TestFactoryImplVtable::<CodePagesTestLargeCodeObjectWithSignalHandlerTest>::new_code_pages_test_large_code_object_with_signal_handler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTestLargeCodeObjectWithSignalHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestLargeCodeObjectWithSignalHandlerTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestLargeCodeObjectWithSignalHandlerTest),
    pub delete: unsafe fn(*mut CodePagesTestLargeCodeObjectWithSignalHandlerTest),
    pub set_up: unsafe fn(*mut CodePagesTestLargeCodeObjectWithSignalHandlerTest),
    pub tear_down: unsafe fn(*mut CodePagesTestLargeCodeObjectWithSignalHandlerTest),
    pub test_body: unsafe fn(*mut CodePagesTestLargeCodeObjectWithSignalHandlerTest),
    pub setup: unsafe fn(*mut CodePagesTestLargeCodeObjectWithSignalHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<CodePagesTestLargeCodeObjectWithSignalHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTestLargeCodeObjectWithSignalHandlerTestVtable {
        destroy: CodePagesTestLargeCodeObjectWithSignalHandlerTest::destroy,
        delete: |p0| unsafe {
            CodePagesTestLargeCodeObjectWithSignalHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodePagesTestLargeCodeObjectWithSignalHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestSortedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodePagesTestSortedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        if !Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) && !HAVE_CODE_PAGES
        {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"instruction_size".as_ptr(),
                c"MemoryChunkLayout::MaxRegularCodeObjectSize()".as_ptr(),
                &raw const instruction_size,
                &MemoryChunkLayout::max_regular_code_object_size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        // Take an initial sample.
        let mut initial_pages = rt::room!(VectorMemoryRange);
        SamplingThread::do_synchronous_sample(
            &raw mut initial_pages,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
        );
        let _initial_pages = rt::guard(&raw mut initial_pages);
        let initial_num_pages = VectorMemoryRange::size(&raw const initial_pages);
        let compare = CodePagesTestSortedTestTestBodyClosure { _empty: 0 };
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let code1: Handle<InstructionStream> = {
                rt::local!(
                    t =
                        CodeBuilder::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            &raw const desc,
                            CodeKind::FOR_TESTING
                        )
                );
                handle::<Tagged<InstructionStream>, InstructionStream>(Code::instruction_stream(CodeBuilder::build(t).arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))
            };
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            code1.deref().base,
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            526,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpace(*code1, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut code3: Handle<InstructionStream>;
            let code2_address: usize;
            {
                rt::scoped!(
                    HandleScope,
                    scope = HandleScope::new(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                // Create three large code objects, we'll delete the middle one and check
                // everything is still sorted.
                let code2: DirectHandle<InstructionStream> = {
                    rt::local!(
                        t = CodeBuilder::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            &raw const desc,
                            CodeKind::FOR_TESTING
                        )
                    );
                    DirectHandle::<InstructionStream>::with_object(Code::instruction_stream(CodeBuilder::build(t).arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))
                };
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Heap::in_space(
                                Isolate::heap(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                )),
                                code2.deref().base,
                                AllocationSpace::CODE_LO_SPACE
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                538,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpace(*code2, CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::local!(
                        t = CodeBuilder::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            &raw const desc,
                            CodeKind::FOR_TESTING
                        )
                    );
                    code3 =
                        handle::<Tagged<InstructionStream>, InstructionStream>(
                            Code::instruction_stream(CodeBuilder::build(t).arrow().arrow()),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                        );
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Heap::in_space(
                                Isolate::heap(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                )),
                                code3.deref().base,
                                AllocationSpace::CODE_LO_SPACE
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                544,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpace(*code3, CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                code2_address = HeapObject::address(code2.arrow().arrow().arrow() as *const HeapObject);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                                Isolate::heap(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                )),
                                HeapObject::address(code1.arrow().arrow() as *const HeapObject),
                                AllocationSpace::CODE_LO_SPACE
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                548,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                                Isolate::heap(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                )),
                                HeapObject::address(code2.arrow().arrow().arrow() as *const HeapObject),
                                AllocationSpace::CODE_LO_SPACE
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                550,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpaceSlow(code2->address(), CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                                Isolate::heap(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                )),
                                HeapObject::address(code3.arrow().arrow() as *const HeapObject),
                                AllocationSpace::CODE_LO_SPACE
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                552,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                // Check that the pages were added.
                let mut pages = rt::room!(VectorMemoryRange);
                SamplingThread::do_synchronous_sample(&raw mut pages, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
                let _pages = rt::guard(&raw mut pages);
                if Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"pages.size()".as_ptr(),
                            c"initial_num_pages".as_ptr(),
                            &VectorMemoryRange::size(&raw const pages),
                            &raw const initial_num_pages,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    558,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"pages.size()".as_ptr(),
                            c"initial_num_pages + 3".as_ptr(),
                            &VectorMemoryRange::size(&raw const pages),
                            &initial_num_pages.wrapping_add(3),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    560,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_sorted(
                                VectorMemoryRange::begin(&raw mut pages),
                                VectorMemoryRange::end(&raw mut pages),
                                compare
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size: 51,
                                    _of: std::marker::PhantomData,
                                },
                                563,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"std::is_sorted(pages.begin(), pages.end(), compare)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                code3 = HandleScope::close_and_escape::<InstructionStream>(&raw mut scope, code3);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            HeapObject::address(code1.arrow().arrow() as *const HeapObject),
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            568,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            code2_address,
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            569,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code2_address, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            HeapObject::address(code3.arrow().arrow() as *const HeapObject),
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            571,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Delete code2.
            {
                // The resource may not be reclaimed because of conservative stack
                // scanning.
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                        Isolate::heap(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    )
                );
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            HeapObject::address(code1.arrow().arrow() as *const HeapObject),
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            581,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!Heap::in_space_slow(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            code2_address,
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            583,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!i_isolate()->heap()->InSpaceSlow(code2_address, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Heap::in_space_slow(
                            Isolate::heap(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            HeapObject::address(code3.arrow().arrow() as *const HeapObject),
                            AllocationSpace::CODE_LO_SPACE
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            585,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut pages = rt::room!(VectorMemoryRange);
            SamplingThread::do_synchronous_sample(&raw mut pages, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
            let _pages = rt::guard(&raw mut pages);
            if Isolate::requires_code_range(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"pages.size()".as_ptr(),
                        c"initial_num_pages".as_ptr(),
                        &VectorMemoryRange::size(&raw const pages),
                        &raw const initial_num_pages,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                590,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"pages.size()".as_ptr(),
                        c"initial_num_pages + 2".as_ptr(),
                        &VectorMemoryRange::size(&raw const pages),
                        &initial_num_pages.wrapping_add(2),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                592,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_sorted(
                            VectorMemoryRange::begin(&raw mut pages),
                            VectorMemoryRange::end(&raw mut pages),
                            compare
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            594,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::is_sorted(pages.begin(), pages.end(), compare)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static CODE_PAGES_TEST_SORTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_sorted_test_test_info() {
    *CODE_PAGES_TEST_SORTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodePagesTestSortedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Sorted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    486,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                486,
            ),
            UniquePtrCodePagesTestSortedTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<CodePagesTestSortedTest>>(TestFactoryImplVtable::<
                        CodePagesTestSortedTest,
                    >::new_code_pages_test_sorted_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestSortedTestTestBodyClosure {
    pub _empty: u8,
}

impl CodePagesTestSortedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: MemoryRange, b: MemoryRange) -> bool { a.start < b.start }
}

impl CodePagesTestSortedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const CODE_PAGES_TEST_SORTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestSortedTestVtable {
    pub destroy: unsafe fn(*mut CodePagesTestSortedTest),
    pub delete: unsafe fn(*mut CodePagesTestSortedTest),
    pub set_up: unsafe fn(*mut CodePagesTestSortedTest),
    pub tear_down: unsafe fn(*mut CodePagesTestSortedTest),
    pub test_body: unsafe fn(*mut CodePagesTestSortedTest),
    pub setup: unsafe fn(*mut CodePagesTestSortedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_PAGES_TEST_SORTED_TEST_VTABLE: rt::Const<(rt::VTable<CodePagesTestSortedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodePagesTestSortedTestVtable {
            destroy: CodePagesTestSortedTest::destroy,
            delete: |p0| unsafe {
                CodePagesTestSortedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodePagesTestSortedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
