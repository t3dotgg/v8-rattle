// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-pages-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Primitive, String_, Undefined};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{MemoryRange, RegisterState};
use crate::include::v8_value::Value;
use crate::lib::__algorithm::is_sorted::is_sorted_9952;
use crate::lib::__atomic::atomic::{
    __Cr_atomic_d82f7, __Cr_atomic_d8969, __atomic_base_MemoryRange_ptr_0, __atomic_base_bool_0,
};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5116_25116, __Cr_unique_ptr_6ddd_76ddd, make_unique_T_712, unique_ptr_0d91, unique_ptr_1209,
    unique_ptr_53c7, unique_ptr_5e58, unique_ptr_7100, unique_ptr_u8_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_MemoryRange;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{CODE_LO_SPACE, CODE_SPACE};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::libsampler::sampler::Sampler;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::lib::__algorithm::find_if::{
    find_if_2b56, find_if_4561, find_if_797a, find_if_ac41, find_if_da43,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_u32, CmpHelperGT_i32_i32, CmpHelperLE_i32_i32, CmpHelperLE_usize_usize, CmpHelperNE_a1e1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub const kHaveCodePages: bool = false;

pub static foo_source: rt::Global<*const i8> = rt::Global::new(c"\n  function foo%d(a, b) {\n    let x = a * b;\n    let y = x ^ b;\n    let z = y / a;\n    return x + y - z;\n  };\n  %%PrepareFunctionForOptimization(foo%d);\n  foo%d(1, 2);\n  foo%d(1, 2);\n  %%OptimizeFunctionOnNextCall(foo%d);\n  foo%d(1, 2);\n".as_ptr());

pub unsafe fn getFooCode(ret: *mut string, n: i32) {
    let kMaxSize: usize = 512;
    rt::local!(foo_replaced, [i8; 512]);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperLE_i32_i32(&raw mut gtest_ar, c"n".as_ptr(), c"999999".as_ptr(), &raw const n, &999999);
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                    52,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    rt::snprintf(foo_replaced as *mut i8, kMaxSize, *foo_source.p(), rt::va!(n, n, n, n, n, n));
    string::ctor_0(ret, foo_replaced as *const i8, rt::zeroed!(allocator<i8>));
}

pub unsafe fn PagesHasExactPage(pages: *mut vector_MemoryRange, search_page: usize) -> bool {
    let addr = search_page as *mut rt::c_void;
    let it = find_if_2b56(
        vector_MemoryRange::begin(pages),
        vector_MemoryRange::end(pages),
        PagesHasExactPage_Lambda_64 { addr },
    );
    !__Cr_op_eq_T_T_bc68b::<MemoryRange>(it, vector_MemoryRange::end(pages))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesHasExactPage_Lambda_64 {
    pub addr: *mut rt::c_void,
}

impl PagesHasExactPage_Lambda_64 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool { r.start == (*this).addr as *const rt::c_void }
}

pub unsafe fn PagesHasExactPage_usize(pages: *mut vector_MemoryRange, search_page: usize, size: usize) -> bool {
    let addr = search_page as *mut rt::c_void;
    let it = find_if_4561(
        vector_MemoryRange::begin(pages),
        vector_MemoryRange::end(pages),
        PagesHasExactPage_Lambda_72 { addr, size },
    );
    !__Cr_op_eq_T_T_bc68b::<MemoryRange>(it, vector_MemoryRange::end(pages))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesHasExactPage_Lambda_72 {
    pub addr: *mut rt::c_void,
    pub size: usize,
}

impl PagesHasExactPage_Lambda_72 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        r.start == (*this).addr as *const rt::c_void && r.length_in_bytes == (*this).size
    }
}

pub unsafe fn PagesContainsRange(pages: *mut vector_MemoryRange, search_address: usize, size: usize) -> bool {
    let addr = search_address as *mut u8;
    let it = find_if_797a(
        vector_MemoryRange::begin(pages),
        vector_MemoryRange::end(pages),
        PagesContainsRange_Lambda { addr, size },
    );
    !__Cr_op_eq_T_T_bc68b::<MemoryRange>(it, vector_MemoryRange::end(pages))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesContainsRange_Lambda {
    pub addr: *mut u8,
    pub size: usize,
}

impl PagesContainsRange_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        let page_start = r.start as *const u8;
        let page_end = page_start.add(r.length_in_bytes);
        (*this).addr as *const u8 >= page_start && (*this).addr.add((*this).size) as *const u8 <= page_end
    }
}

pub unsafe fn PagesContainsAddress(pages: *mut vector_MemoryRange, search_address: usize) -> bool {
    PagesContainsRange(pages, search_address, 0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_CodeRangeCorrectContents_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_CodeRangeCorrectContents_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_CodeRangeCorrectContents_Test),
    pub delete: unsafe fn(*mut CodePagesTest_CodeRangeCorrectContents_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_CodeRangeCorrectContents_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_CodeRangeCorrectContents_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_CodeRangeCorrectContents_Test),
    pub Setup: unsafe fn(*mut CodePagesTest_CodeRangeCorrectContents_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_CodeRangeCorrectContents_Test_VTABLE: rt::Const<(
    rt::VTable<CodePagesTest_CodeRangeCorrectContents_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTest_CodeRangeCorrectContents_Test_vtable {
        destroy: CodePagesTest_CodeRangeCorrectContents_Test::dtor,
        delete: |p0| unsafe {
            CodePagesTest_CodeRangeCorrectContents_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodePagesTest_CodeRangeCorrectContents_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodePagesTest_CodeRangeCorrectContents_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodePagesTest_CodeRangeCorrectContents_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )) {
            return;
        }
        let pages = Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let code_region =
            Heap::code_region(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!(*code_region).is_empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!code_region.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // We should only have the code range and the embedded code range.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"pages->size()".as_ptr(),
                &2,
                &vector_MemoryRange::size(pages),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PagesHasExactPage_usize(
                    pages,
                    (*code_region).begin(),
                    (*code_region).size(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PagesHasExactPage(pages, code_region.begin(), code_region.size())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PagesHasExactPage_usize(
                    pages,
                    Isolate::CurrentEmbeddedBlobCode() as usize,
                    Isolate::CurrentEmbeddedBlobCodeSize() as usize,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_15.p(), &raw const gtest_are_.assertion_result, c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->CurrentEmbeddedBlobCode()), i_isolate()->CurrentEmbeddedBlobCodeSize())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        if Isolate::is_short_builtin_calls_enabled(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ) {
            // In this case embedded blob code must be included via code_region.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(PagesContainsRange(
                        pages,
                        Isolate::embedded_blob_code(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        ) as usize,
                        Isolate::embedded_blob_code_size(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        ) as usize,
                    )),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_19, string);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            115,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_19.p(), &raw const gtest_are_.assertion_result, c"PagesContainsRange( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_19.live()
                            }),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
        } else {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(PagesHasExactPage_usize(
                        pages,
                        Isolate::embedded_blob_code(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        ) as usize,
                        Isolate::embedded_blob_code_size(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                        ) as usize,
                    )),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_20, Message);
                        rt::temp!(t_23, string);
                        rt::temp!(t_22, AssertHelper);
                        Message::ctor(t_20.p());
                        let a_21 = t_20.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_22.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            119,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(t_23.p(), &raw const gtest_are_.assertion_result, c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_23.live()
                            }),
                        );
                        AssertHelper::op_assign(t_22.live(), a_21);
                    }
                }
            }
        }
    }
}

pub static CodePagesTest_CodeRangeCorrectContents_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_CodeRangeCorrectContents_Test_test_info_() {
    *CodePagesTest_CodeRangeCorrectContents_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d91);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeRangeCorrectContents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_0d91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_CodeRangeCorrectContents_Test>>(
                    TestFactoryImpl::<CodePagesTest_CodeRangeCorrectContents_Test>::internal_new_57da0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_CodeRangeCorrectContents_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_CodePagesCorrectContents_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_CodePagesCorrectContents_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_CodePagesCorrectContents_Test),
    pub delete: unsafe fn(*mut CodePagesTest_CodePagesCorrectContents_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_CodePagesCorrectContents_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_CodePagesCorrectContents_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_CodePagesCorrectContents_Test),
    pub Setup: unsafe fn(*mut CodePagesTest_CodePagesCorrectContents_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_CodePagesCorrectContents_Test_VTABLE: rt::Const<(
    rt::VTable<CodePagesTest_CodePagesCorrectContents_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTest_CodePagesCorrectContents_Test_vtable {
        destroy: CodePagesTest_CodePagesCorrectContents_Test::dtor,
        delete: |p0| unsafe {
            CodePagesTest_CodePagesCorrectContents_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodePagesTest_CodePagesCorrectContents_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodePagesTest_CodePagesCorrectContents_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodePagesTest_CodePagesCorrectContents_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !kHaveCodePages {
            return;
        }
        let pages = Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        // There might be other pages already.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_u32(
                &raw mut gtest_ar,
                c"pages->size()".as_ptr(),
                c"1u".as_ptr(),
                &vector_MemoryRange::size(pages),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let code_region =
            Heap::code_region(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*code_region).is_empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"code_region.is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // We should have the embedded code range even when there is no regular code
        // range.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PagesHasExactPage_usize(
                    pages,
                    Isolate::embedded_blob_code(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )) as usize,
                    Isolate::embedded_blob_code_size(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    ) as usize,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_11.p(), &raw const gtest_are_.assertion_result, c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CodePagesTest_CodePagesCorrectContents_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_CodePagesCorrectContents_Test_test_info_() {
    *CodePagesTest_CodePagesCorrectContents_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e58);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodePagesCorrectContents".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                123,
            ),
            unique_ptr_5e58::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_CodePagesCorrectContents_Test>>(
                    TestFactoryImpl::<CodePagesTest_CodePagesCorrectContents_Test>::internal_new_eca89(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_CodePagesCorrectContents_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_OptimizedCodeWithCodeRange_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_OptimizedCodeWithCodeRange_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodeRange_Test),
    pub delete: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodeRange_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodeRange_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodeRange_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodeRange_Test),
    pub Setup: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodeRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_OptimizedCodeWithCodeRange_Test_VTABLE: rt::Const<(
    rt::VTable<CodePagesTest_OptimizedCodeWithCodeRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTest_OptimizedCodeWithCodeRange_Test_vtable {
        destroy: CodePagesTest_OptimizedCodeWithCodeRange_Test::dtor,
        delete: |p0| unsafe {
            CodePagesTest_OptimizedCodeWithCodeRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodePagesTest_OptimizedCodeWithCodeRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodePagesTest_OptimizedCodeWithCodeRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodePagesTest_OptimizedCodeWithCodeRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        if !Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )) {
            return;
        }
        let _scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        rt::local!(foo_str, string);
        getFooCode(foo_str, 1);
        let _foo_str = rt::guard(foo_str);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            string::__Cr_c_str_const_e0295(foo_str),
        );
        let local_foo = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"foo1".as_ptr(),
                    ),
                ),
            ),
        ));
        let foo = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const local_foo), false),
            SourceLocation::CurrentIfDebug(),
        );
        let code = JSFunction::code(
            foo.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        // We don't produce optimized code when run with --no-turbofan and
        // --no-maglev.
        if !Code::is_optimized_code(code.op_arrow()) {
            return;
        }
        let foo_code = Code::instruction_stream(code.op_arrow());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                    Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                    foo_code.base,
                    CODE_SPACE,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->heap()->InSpace(foo_code, CODE_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let pages = Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PagesContainsAddress(pages, foo_code.base.address())),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PagesContainsAddress(pages, foo_code.address())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CodePagesTest_OptimizedCodeWithCodeRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_OptimizedCodeWithCodeRange_Test_test_info_() {
    *CodePagesTest_OptimizedCodeWithCodeRange_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6ddd_76ddd);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptimizedCodeWithCodeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                140,
            ),
            __Cr_unique_ptr_6ddd_76ddd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_OptimizedCodeWithCodeRange_Test>>(
                    TestFactoryImpl::<CodePagesTest_OptimizedCodeWithCodeRange_Test>::internal_new_5bc09(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_OptimizedCodeWithCodeRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_OptimizedCodeWithCodePages_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_OptimizedCodeWithCodePages_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodePages_Test),
    pub delete: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodePages_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodePages_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodePages_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodePages_Test),
    pub Setup: unsafe fn(*mut CodePagesTest_OptimizedCodeWithCodePages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_OptimizedCodeWithCodePages_Test_VTABLE: rt::Const<(
    rt::VTable<CodePagesTest_OptimizedCodeWithCodePages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTest_OptimizedCodeWithCodePages_Test_vtable {
        destroy: CodePagesTest_OptimizedCodeWithCodePages_Test::dtor,
        delete: |p0| unsafe {
            CodePagesTest_OptimizedCodeWithCodePages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodePagesTest_OptimizedCodeWithCodePages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodePagesTest_OptimizedCodeWithCodePages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodePagesTest_OptimizedCodeWithCodePages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !kHaveCodePages {
            return;
        }
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the CollectGarbage() call.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let mut created_page: *const rt::c_void = std::ptr::null::<rt::c_void>();
        let mut num_foos_created: i32 = 0;
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let mut num_code_pages: usize = 0;
            let mut initial_num_code_pages: usize = 0;
            // Keep generating new code until a new code page is added to the list.
            for n in 0..999999i32 {
                // Compile and optimize the code and get a reference to it.
                rt::local!(foo_str, string);
                getFooCode(foo_str, n);
                let _foo_str = rt::guard(foo_str);
                rt::local!(foo_name, [i8; 10]);
                rt::snprintf(foo_name as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(n));
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    string::__Cr_c_str_const_e0295(foo_str),
                );
                let local_foo = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
                    &mut Object::Get_Local_Context_Local_Value(
                        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                        )))),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<String_>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                foo_name as *const i8,
                            ),
                        ),
                    ),
                ));
                let foo = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
                    Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const local_foo), false),
                    SourceLocation::CurrentIfDebug(),
                );
                // If there is baseline code, check that it's only due to
                // --always-sparkplug (if this check fails, we'll have to re-think this
                // test).
                if SharedFunctionInfo::HasBaselineCode(
                    JSFunction::shared(foo.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ) {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_FlagValue_bool_ref_0(
                                (*v8_flags.p()).always_sparkplug,
                            ),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_4, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                        __size_: 51,
                                        _of: std::marker::PhantomData,
                                    },
                                    200,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_4.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"v8_flags.always_sparkplug".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_4.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    return;
                }
                let code = JSFunction::code(
                    foo.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    ),
                );
                // We don't produce optimized code when run with --no-turbofan and
                // --no-maglev.
                if !Code::is_optimized_code(code.op_arrow()) {
                    return;
                }
                let foo_code = Code::instruction_stream(code.op_arrow());
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            )),
                            foo_code.base,
                            CODE_SPACE,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                209,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpace(foo_code, CODE_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_8.live()
                                }),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
                // Check that the generated code ended up in one of the code pages
                // returned by GetCodePages().
                let foo_code_ptr = foo_code.base.address() as *mut u8;
                let pages =
                    Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ));
                // Wait until after we have created the first function to take the initial
                // number of pages so that this test isn't brittle to irrelevant
                // implementation details.
                if n == 0 {
                    initial_num_code_pages = vector_MemoryRange::size(pages);
                }
                num_code_pages = vector_MemoryRange::size(pages);
                // Check that the code object was allocation on any of the pages returned
                // by GetCodePages().
                let it = find_if_da43(
                    vector_MemoryRange::begin(pages),
                    vector_MemoryRange::end(pages),
                    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227 { foo_code_ptr },
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperNE_a1e1(
                        &raw mut gtest_ar,
                        c"it".as_ptr(),
                        c"pages->end()".as_ptr(),
                        &raw const it,
                        &vector_MemoryRange::end(pages),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor(
                                t_11.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                233,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                    }
                }
                // Store the page that was created just for our functions - we expect it
                // to be removed later.
                if num_code_pages > initial_num_code_pages {
                    created_page = (*it.op_arrow()).start;
                    num_foos_created = n.wrapping_add(1);
                    break;
                }
            }
            rt::check!(!created_page.is_null(), V8_Fatal, c"(created_page) != nullptr");
        }
        // Now delete all our foos and force a GC and check that the page is removed
        // from the list.
        {
            let _scope_2 =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            for n in 0..num_foos_created {
                rt::local!(foo_name, [i8; 10]);
                rt::snprintf(foo_name as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(n));
                Object::Set_Local_Context_Local_Value_Local_Value(
                    Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                    )))),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    Local::<Value>::new_T_373::<String_>(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            foo_name as *const i8,
                        ),
                    ),
                    Local::<Value>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ))),
                )
                .Check();
            }
        }
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                std::ptr::null_mut::<Isolate>(),
            );
        }
        let pages = Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let it = find_if_ac41(
            vector_MemoryRange::begin(pages),
            vector_MemoryRange::end(pages),
            CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270 { created_page },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55::<MemoryRange>(
                &raw mut gtest_ar,
                c"it".as_ptr(),
                c"pages->end()".as_ptr(),
                &raw const it,
                &vector_MemoryRange::end(pages),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static CodePagesTest_OptimizedCodeWithCodePages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_OptimizedCodeWithCodePages_Test_test_info_() {
    *CodePagesTest_OptimizedCodeWithCodePages_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1209);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptimizedCodeWithCodePages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_1209::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_OptimizedCodeWithCodePages_Test>>(
                    TestFactoryImpl::<CodePagesTest_OptimizedCodeWithCodePages_Test>::internal_new_6acdf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_OptimizedCodeWithCodePages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227 {
    pub foo_code_ptr: *mut u8,
}

impl CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        let page_start = r.start as *const u8;
        let page_end = page_start.add(r.length_in_bytes);
        (*this).foo_code_ptr as *const u8 >= page_start && ((*this).foo_code_ptr as *const u8) < page_end
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270 {
    pub created_page: *const rt::c_void,
}

impl CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool { r.start == (*this).created_page }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_LargeCodeObject_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_LargeCodeObject_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_LargeCodeObject_Test),
    pub delete: unsafe fn(*mut CodePagesTest_LargeCodeObject_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_LargeCodeObject_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_LargeCodeObject_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_LargeCodeObject_Test),
    pub Setup: unsafe fn(*mut CodePagesTest_LargeCodeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_LargeCodeObject_Test_VTABLE: rt::Const<(
    rt::VTable<CodePagesTest_LargeCodeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTest_LargeCodeObject_Test_vtable {
        destroy: CodePagesTest_LargeCodeObject_Test::dtor,
        delete: |p0| unsafe {
            CodePagesTest_LargeCodeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodePagesTest_LargeCodeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodePagesTest_LargeCodeObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodePagesTest_LargeCodeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the CollectGarbage() call.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        if !Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )) && !kHaveCodePages
        {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::kPageSize + 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"instruction_size".as_ptr(),
                c"MemoryChunkLayout::MaxRegularCodeObjectSize()".as_ptr(),
                &raw const instruction_size,
                &MemoryChunkLayout::MaxRegularCodeObjectSize(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut instructions = unique_ptr_u8_array::new_445(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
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
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let foo_code: DirectHandle<Code> = {
                rt::local!(t_5, Factory_CodeBuilder);
                Factory_CodeBuilder::ctor(
                    t_5,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    &raw const desc,
                    code_kind::FOR_TESTING,
                );
                DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_5))
            };
            let foo_istream = DirectHandle::<InstructionStream>::internal_new_T_Isolate_ptr_439a9(
                Code::instruction_stream(foo_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        foo_istream.internal_op_deref_const_6bcd5().base,
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            305,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpace(*foo_istream, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_9.live()
                            }),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            let pages = Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
            if Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagesContainsAddress(
                            pages,
                            HeapObject::address(
                                foo_istream.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_13, string);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                310,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesContainsAddress(pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagesHasExactPage(
                            pages,
                            HeapObject::address(
                                foo_istream.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_17, string);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                312,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_17.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesHasExactPage(pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_17.live()
                                }),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
            }
            HeapObject::address(foo_istream.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
        };
        // Delete the large code object.
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                std::ptr::null_mut::<Isolate>(),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Heap::InSpaceSlow(
                    Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                    stale_code_address,
                    CODE_LO_SPACE,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        326,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!i_isolate()->heap()->InSpaceSlow(stale_code_address, CODE_LO_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        // Check that it was removed from CodePages.
        let pages = Isolate::GetCodePages(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!PagesHasExactPage(pages, stale_code_address)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!PagesHasExactPage(pages, stale_code_address)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static CodePagesTest_LargeCodeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_LargeCodeObject_Test_test_info_() {
    *CodePagesTest_LargeCodeObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53c7);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeCodeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_53c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_LargeCodeObject_Test>>(TestFactoryImpl::<
                    CodePagesTest_LargeCodeObject_Test,
                >::internal_new_abe6d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_LargeCodeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub const kBufSize: usize = crate::include::v8_isolate::Isolate::kMinCodePagesBufferSize;

pub static kBufSize_: rt::Const<usize> = rt::Const::new(kBufSize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSender {
    pub base: Sampler,
    pub sample_semaphore_: Semaphore,
    pub code_pages_copy_: __Cr_atomic_d8969<*mut MemoryRange>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSender_vtable {
    pub destroy: unsafe fn(*mut SignalSender),
    pub delete: unsafe fn(*mut SignalSender),
    pub SampleStack: unsafe fn(*mut SignalSender, *const RegisterState),
}

impl rt::Destroy for SignalSender {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalSender) { SignalSender::dtor(this) }
}

pub static SignalSender_VTABLE: rt::Const<(rt::VTable<SignalSender_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalSender_vtable {
        destroy: SignalSender::dtor,
        delete: |p0| unsafe {
            SignalSender::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SampleStack: SignalSender::SampleStack,
    },
},));

impl SignalSender {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SignalSender_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::dtor(&raw mut (*this).sample_semaphore_);
        Sampler::dtor(this as *mut Sampler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        Sampler::ctor(this as *mut Sampler, isolate);
        (*this).base.vptr = &raw const SignalSender_VTABLE.0.0.slots as *const rt::Table;
        Semaphore::ctor(&raw mut (*this).sample_semaphore_, 0);
        (*this).code_pages_copy_ = __Cr_atomic_d8969::<*mut MemoryRange>::new_T(std::ptr::null_mut::<MemoryRange>());
    }

    /// Called during the signal/thread suspension.
    #[inline]
    pub unsafe fn SampleStack(this: *mut Self, regs: *const RegisterState) {
        let code_pages_copy = __atomic_base_MemoryRange_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).code_pages_copy_.base,
            memory_order_seq_cst,
        );
        rt::check!(!code_pages_copy.is_null(), V8_Fatal, c"(code_pages_copy) != nullptr");
        let num_pages =
            crate::include::v8_isolate::Isolate::CopyCodePages((*this).base.isolate_, kBufSize, code_pages_copy);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"num_pages".as_ptr(),
                c"kBufSize".as_ptr(),
                &raw const num_pages,
                kBufSize_.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Semaphore::Signal(&raw mut (*this).sample_semaphore_);
    }

    /// Called on the sampling thread to trigger a sample. Blocks until the sample
    /// is finished.
    #[inline]
    pub unsafe fn SampleIntoVector(this: *mut Self, output_buffer: *mut MemoryRange) {
        __atomic_base_MemoryRange_ptr_0::store(
            &raw mut (*this).code_pages_copy_.base,
            output_buffer,
            memory_order_seq_cst,
        );
        Sampler::DoSample(this as *mut Sampler);
        Semaphore::Wait(&raw mut (*this).sample_semaphore_);
        __atomic_base_MemoryRange_ptr_0::store(
            &raw mut (*this).code_pages_copy_.base,
            std::ptr::null_mut::<MemoryRange>(),
            memory_order_seq_cst,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread {
    pub base: Thread,
    pub running_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub signal_sender_: *mut SignalSender,
    pub code_pages_copy_: [MemoryRange; kBufSize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread_vtable {
    pub destroy: unsafe fn(*mut SamplingThread),
    pub delete: unsafe fn(*mut SamplingThread),
    pub Run: unsafe fn(*mut SamplingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SamplingThread),
    pub Dispatch: unsafe fn(*mut SamplingThread),
}

impl rt::Destroy for SamplingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingThread) { SamplingThread::dtor(this) }
}

pub static SamplingThread_VTABLE: rt::Const<(rt::VTable<SamplingThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplingThread_vtable {
        destroy: SamplingThread::dtor,
        delete: |p0| unsafe {
            SamplingThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SamplingThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl SamplingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, signal_sender: *mut SignalSender) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"SamplingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const SamplingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).running_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(true);
        (*this).signal_sender_ = signal_sender;
        rt::construct_array(
            &raw mut (*this).code_pages_copy_ as *mut MemoryRange,
            rt::len(&raw const (*this).code_pages_copy_),
            |e_1| *e_1 = MemoryRange::new(),
        );
    }

    /// Blocks until a sample is taken.
    #[inline]
    pub unsafe fn TriggerSample(this: *mut Self) {
        SignalSender::SampleIntoVector((*this).signal_sender_, &raw mut (*this).code_pages_copy_ as *mut MemoryRange);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).running_.base,
            memory_order_seq_cst,
        ) {
            Self::TriggerSample(this);
        }
    }

    /// Called from the main thread. Blocks until a sample is taken. Not
    /// thread-safe so do not call while this thread is running.
    #[inline]
    pub unsafe fn DoSynchronousSample(ret: *mut vector_MemoryRange, isolate: *mut crate::include::v8_isolate::Isolate) {
        rt::local!(code_pages_copy, [MemoryRange; kBufSize]);
        rt::construct_array(code_pages_copy as *mut MemoryRange, rt::len(code_pages_copy), |e_1| {
            *e_1 = MemoryRange::new()
        });
        let num_pages =
            crate::include::v8_isolate::Isolate::CopyCodePages(isolate, kBufSize, code_pages_copy as *mut MemoryRange);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"num_pages".as_ptr(),
                c"kBufSize".as_ptr(),
                &raw const num_pages,
                kBufSize_.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        vector_MemoryRange::__Cr_ctor_T_T_211_fca0f(
            ret,
            code_pages_copy as *mut MemoryRange,
            (code_pages_copy as *mut MemoryRange).add(num_pages),
        );
    }

    #[inline]
    pub unsafe fn Stop(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).running_.base, false, memory_order_seq_cst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_LargeCodeObjectWithSignalHandler_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_LargeCodeObjectWithSignalHandler_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_LargeCodeObjectWithSignalHandler_Test),
    pub delete: unsafe fn(*mut CodePagesTest_LargeCodeObjectWithSignalHandler_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_LargeCodeObjectWithSignalHandler_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_LargeCodeObjectWithSignalHandler_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_LargeCodeObjectWithSignalHandler_Test),
    pub Setup:
        unsafe fn(*mut CodePagesTest_LargeCodeObjectWithSignalHandler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_LargeCodeObjectWithSignalHandler_Test_VTABLE: rt::Const<(
    rt::VTable<CodePagesTest_LargeCodeObjectWithSignalHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodePagesTest_LargeCodeObjectWithSignalHandler_Test_vtable {
        destroy: CodePagesTest_LargeCodeObjectWithSignalHandler_Test::dtor,
        delete: |p0| unsafe {
            CodePagesTest_LargeCodeObjectWithSignalHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodePagesTest_LargeCodeObjectWithSignalHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodePagesTest_LargeCodeObjectWithSignalHandler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodePagesTest_LargeCodeObjectWithSignalHandler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the CollectGarbage() call.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        if !Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )) && !kHaveCodePages
        {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::kPageSize + 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"instruction_size".as_ptr(),
                c"MemoryChunkLayout::MaxRegularCodeObjectSize()".as_ptr(),
                &raw const instruction_size,
                &MemoryChunkLayout::MaxRegularCodeObjectSize(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut instructions = unique_ptr_u8_array::new_445(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        rt::local!(signal_sender, SignalSender);
        SignalSender::ctor(
            signal_sender,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _signal_sender = rt::guard(signal_sender);
        Sampler::Start(signal_sender as *mut Sampler);
        // Take an initial sample.
        let mut initial_pages = rt::room!(vector_MemoryRange);
        SamplingThread::DoSynchronousSample(
            &raw mut initial_pages,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _initial_pages = rt::guard(&raw mut initial_pages);
        rt::local!(sampling_thread, SamplingThread);
        SamplingThread::ctor(sampling_thread, signal_sender);
        let _sampling_thread = rt::guard(sampling_thread);
        Thread::StartSynchronously(sampling_thread as *mut Thread);
        let stale_code_address: usize = {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let foo_code: DirectHandle<Code> = {
                rt::local!(t_5, Factory_CodeBuilder);
                Factory_CodeBuilder::ctor(
                    t_5,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    &raw const desc,
                    code_kind::FOR_TESTING,
                );
                DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_5))
            };
            let foo_istream = DirectHandle::<InstructionStream>::internal_new_T_Isolate_ptr_439a9(
                Code::instruction_stream(foo_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        foo_istream.internal_op_deref_const_6bcd5().base,
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            444,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpace(*foo_istream, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_9.live()
                            }),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            // Do a synchronous sample to ensure that we capture the state with the
            // extra code page.
            SamplingThread::Stop(sampling_thread);
            Thread::Join(sampling_thread as *mut Thread);
            // Check that the page was added.
            let mut pages = rt::room!(vector_MemoryRange);
            SamplingThread::DoSynchronousSample(
                &raw mut pages,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _pages = rt::guard(&raw mut pages);
            if Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagesContainsAddress(
                            &raw mut pages,
                            HeapObject::address(
                                foo_istream.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_13, string);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                455,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesContainsAddress(&pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(PagesHasExactPage(
                            &raw mut pages,
                            HeapObject::address(
                                foo_istream.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_17, string);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                457,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_17.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"PagesHasExactPage(&pages, foo_istream->address())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_17.live()
                                }),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
            }
            HeapObject::address(foo_istream.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
        };
        // Start async sampling again to detect threading issues.
        Thread::StartSynchronously(sampling_thread as *mut Thread);
        // Delete the large code object.
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                std::ptr::null_mut::<Isolate>(),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Heap::InSpaceSlow(
                    Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                    stale_code_address,
                    CODE_LO_SPACE,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, string);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!i_isolate()->heap()->InSpaceSlow(stale_code_address, CODE_LO_SPACE)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        SamplingThread::Stop(sampling_thread);
        Thread::Join(sampling_thread as *mut Thread);
        let mut pages = rt::room!(vector_MemoryRange);
        SamplingThread::DoSynchronousSample(
            &raw mut pages,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _pages_2 = rt::guard(&raw mut pages);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!PagesHasExactPage(&raw mut pages, stale_code_address)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!PagesHasExactPage(&pages, stale_code_address)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        Sampler::Stop(signal_sender as *mut Sampler);
    }
}

pub static CodePagesTest_LargeCodeObjectWithSignalHandler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_LargeCodeObjectWithSignalHandler_Test_test_info_() {
    *CodePagesTest_LargeCodeObjectWithSignalHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5116_25116);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LargeCodeObjectWithSignalHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                395,
            ),
            __Cr_unique_ptr_5116_25116::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_LargeCodeObjectWithSignalHandler_Test>>(
                    TestFactoryImpl::<CodePagesTest_LargeCodeObjectWithSignalHandler_Test>::internal_new_68c3f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_LargeCodeObjectWithSignalHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_Sorted_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_Sorted_Test_vtable {
    pub destroy: unsafe fn(*mut CodePagesTest_Sorted_Test),
    pub delete: unsafe fn(*mut CodePagesTest_Sorted_Test),
    pub SetUp: unsafe fn(*mut CodePagesTest_Sorted_Test),
    pub TearDown: unsafe fn(*mut CodePagesTest_Sorted_Test),
    pub TestBody: unsafe fn(*mut CodePagesTest_Sorted_Test),
    pub Setup: unsafe fn(*mut CodePagesTest_Sorted_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodePagesTest_Sorted_Test_VTABLE: rt::Const<(rt::VTable<CodePagesTest_Sorted_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodePagesTest_Sorted_Test_vtable {
            destroy: CodePagesTest_Sorted_Test::dtor,
            delete: |p0| unsafe {
                CodePagesTest_Sorted_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodePagesTest_Sorted_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodePagesTest_Sorted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const CodePagesTest_Sorted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the CollectGarbage() call.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        if !Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )) && !kHaveCodePages
        {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::kPageSize + 1;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"instruction_size".as_ptr(),
                c"MemoryChunkLayout::MaxRegularCodeObjectSize()".as_ptr(),
                &raw const instruction_size,
                &MemoryChunkLayout::MaxRegularCodeObjectSize(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut instructions = unique_ptr_u8_array::new_445(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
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
        let mut initial_pages = rt::room!(vector_MemoryRange);
        SamplingThread::DoSynchronousSample(
            &raw mut initial_pages,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _initial_pages = rt::guard(&raw mut initial_pages);
        let initial_num_pages = vector_MemoryRange::size(&raw const initial_pages);
        let compare = CodePagesTest_Sorted_Test_TestBody_Lambda { _empty: 0 };
        {
            let _outer_scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let code1: Handle<InstructionStream> = {
                rt::local!(t_5, Factory_CodeBuilder);
                Factory_CodeBuilder::ctor(
                    t_5,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    &raw const desc,
                    code_kind::FOR_TESTING,
                );
                internal_handle_T_Isolate_ptr_72_3c72b::<InstructionStream>(
                    Code::instruction_stream(
                        Factory_CodeBuilder::Build(t_5).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                )
            };
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        code1.internal_op_deref_const_a21ff().base,
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            526,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_9.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpace(*code1, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_9.live()
                            }),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            let mut code3: Handle<InstructionStream>;
            let code2_address: usize;
            {
                let mut scope =
                    HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ));
                let _scope = rt::guard(&raw mut scope);
                // Create three large code objects, we'll delete the middle one and check
                // everything is still sorted.
                let code2: DirectHandle<InstructionStream> = {
                    rt::local!(t_10, Factory_CodeBuilder);
                    Factory_CodeBuilder::ctor(
                        t_10,
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        &raw const desc,
                        code_kind::FOR_TESTING,
                    );
                    DirectHandle::<InstructionStream>::internal_new_T_Isolate_ptr_439a9(
                        Code::instruction_stream(
                            Factory_CodeBuilder::Build(t_10).internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )
                };
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            )),
                            code2.internal_op_deref_const_6bcd5().base,
                            CODE_LO_SPACE,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_14, string);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                538,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_14.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpace(*code2, CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_14.live()
                                }),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
                {
                    rt::local!(t_15, Factory_CodeBuilder);
                    Factory_CodeBuilder::ctor(
                        t_15,
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        &raw const desc,
                        code_kind::FOR_TESTING,
                    );
                    code3 = internal_handle_T_Isolate_ptr_72_3c72b::<InstructionStream>(
                        Code::instruction_stream(
                            Factory_CodeBuilder::Build(t_15).internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    );
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Heap::InSpace(
                            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            )),
                            code3.internal_op_deref_const_a21ff().base,
                            CODE_LO_SPACE,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_19, string);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_18.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                544,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_19.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpace(*code3, CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_19.live()
                                }),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                    }
                }
                code2_address = HeapObject::address(
                    code2.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            )),
                            HeapObject::address(code1.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                            CODE_LO_SPACE,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_20, Message);
                            rt::temp!(t_23, string);
                            rt::temp!(t_22, AssertHelper);
                            Message::ctor(t_20.p());
                            let a_21 = t_20.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_22.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                548,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_23.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_23.live()
                                }),
                            );
                            AssertHelper::op_assign(t_22.live(), a_21);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            )),
                            HeapObject::address(
                                code2.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                            ),
                            CODE_LO_SPACE,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_24, Message);
                            rt::temp!(t_27, string);
                            rt::temp!(t_26, AssertHelper);
                            Message::ctor(t_24.p());
                            let a_25 = t_24.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_26.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                550,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_27.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpaceSlow(code2->address(), CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_27.live()
                                }),
                            );
                            AssertHelper::op_assign(t_26.live(), a_25);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            )),
                            HeapObject::address(code3.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                            CODE_LO_SPACE,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_28, Message);
                            rt::temp!(t_31, string);
                            rt::temp!(t_30, AssertHelper);
                            Message::ctor(t_28.p());
                            let a_29 = t_28.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_30.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                552,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_31.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_31.live()
                                }),
                            );
                            AssertHelper::op_assign(t_30.live(), a_29);
                        }
                    }
                }
                // Check that the pages were added.
                let mut pages = rt::room!(vector_MemoryRange);
                SamplingThread::DoSynchronousSample(
                    &raw mut pages,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                );
                let _pages = rt::guard(&raw mut pages);
                if Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"pages.size()".as_ptr(),
                            c"initial_num_pages".as_ptr(),
                            &vector_MemoryRange::size(&raw const pages),
                            &raw const initial_num_pages,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_32, Message);
                                rt::temp!(t_34, AssertHelper);
                                Message::ctor(t_32.p());
                                let a_33 = t_32.live() as *const Message;
                                AssertHelper::ctor(
                                    t_34.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    558,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_34.live(), a_33);
                            }
                        }
                    }
                } else {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_usize_usize(
                            &raw mut gtest_ar,
                            c"pages.size()".as_ptr(),
                            c"initial_num_pages + 3".as_ptr(),
                            &vector_MemoryRange::size(&raw const pages),
                            &initial_num_pages.wrapping_add(3),
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_35, Message);
                                rt::temp!(t_37, AssertHelper);
                                Message::ctor(t_35.p());
                                let a_36 = t_35.live() as *const Message;
                                AssertHelper::ctor(
                                    t_37.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    560,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_37.live(), a_36);
                            }
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(is_sorted_9952(
                            vector_MemoryRange::begin(&raw mut pages),
                            vector_MemoryRange::end(&raw mut pages),
                            compare,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_38, Message);
                            rt::temp!(t_41, string);
                            rt::temp!(t_40, AssertHelper);
                            Message::ctor(t_38.p());
                            let a_39 = t_38.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_40.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                    __size_: 51,
                                    _of: std::marker::PhantomData,
                                },
                                563,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_41.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"std::is_sorted(pages.begin(), pages.end(), compare)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_41.live()
                                }),
                            );
                            AssertHelper::op_assign(t_40.live(), a_39);
                        }
                    }
                }
                code3 = HandleScope::internal_CloseAndEscape_T_254_d0f9d::<InstructionStream>(&raw mut scope, code3);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        HeapObject::address(code1.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_42, Message);
                        rt::temp!(t_45, string);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            568,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_45.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_45.live()
                            }),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        code2_address,
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_46, Message);
                        rt::temp!(t_49, string);
                        rt::temp!(t_48, AssertHelper);
                        Message::ctor(t_46.p());
                        let a_47 = t_46.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_48.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            569,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_49.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code2_address, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_49.live()
                            }),
                        );
                        AssertHelper::op_assign(t_48.live(), a_47);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        HeapObject::address(code3.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_50, Message);
                        rt::temp!(t_53, string);
                        rt::temp!(t_52, AssertHelper);
                        Message::ctor(t_50.p());
                        let a_51 = t_50.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_52.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            571,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_53.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_53.live()
                            }),
                        );
                        AssertHelper::op_assign(t_52.live(), a_51);
                    }
                }
            }
            // Delete code2.
            {
                // The resource may not be reclaimed because of conservative stack
                // scanning.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    std::ptr::null_mut::<Isolate>(),
                );
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        HeapObject::address(code1.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_54, Message);
                        rt::temp!(t_57, string);
                        rt::temp!(t_56, AssertHelper);
                        Message::ctor(t_54.p());
                        let a_55 = t_54.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_56.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            581,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_57.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_57.live()
                            }),
                        );
                        AssertHelper::op_assign(t_56.live(), a_55);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!Heap::InSpaceSlow(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        code2_address,
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_61, string);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            583,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_61.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!i_isolate()->heap()->InSpaceSlow(code2_address, CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_61.live()
                            }),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Heap::InSpaceSlow(
                        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )),
                        HeapObject::address(code3.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                        CODE_LO_SPACE,
                    )),
                    expected_result: true,
                };
                let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_62, Message);
                        rt::temp!(t_65, string);
                        rt::temp!(t_64, AssertHelper);
                        Message::ctor(t_62.p());
                        let a_63 = t_62.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_64.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            585,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_65.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_65.live()
                            }),
                        );
                        AssertHelper::op_assign(t_64.live(), a_63);
                    }
                }
            }
            let mut pages = rt::room!(vector_MemoryRange);
            SamplingThread::DoSynchronousSample(
                &raw mut pages,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _pages_2 = rt::guard(&raw mut pages);
            if Isolate::RequiresCodeRange(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"pages.size()".as_ptr(),
                        c"initial_num_pages".as_ptr(),
                        &vector_MemoryRange::size(&raw const pages),
                        &raw const initial_num_pages,
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_66, Message);
                            rt::temp!(t_68, AssertHelper);
                            Message::ctor(t_66.p());
                            let a_67 = t_66.live() as *const Message;
                            AssertHelper::ctor(
                                t_68.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                590,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_68.live(), a_67);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"pages.size()".as_ptr(),
                        c"initial_num_pages + 2".as_ptr(),
                        &vector_MemoryRange::size(&raw const pages),
                        &initial_num_pages.wrapping_add(2),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_69, Message);
                            rt::temp!(t_71, AssertHelper);
                            Message::ctor(t_69.p());
                            let a_70 = t_69.live() as *const Message;
                            AssertHelper::ctor(
                                t_71.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                592,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_71.live(), a_70);
                        }
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(is_sorted_9952(
                        vector_MemoryRange::begin(&raw mut pages),
                        vector_MemoryRange::end(&raw mut pages),
                        compare,
                    )),
                    expected_result: true,
                };
                let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_72, Message);
                        rt::temp!(t_75, string);
                        rt::temp!(t_74, AssertHelper);
                        Message::ctor(t_72.p());
                        let a_73 = t_72.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_74.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            594,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_75.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"std::is_sorted(pages.begin(), pages.end(), compare)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_75.live()
                            }),
                        );
                        AssertHelper::op_assign(t_74.live(), a_73);
                    }
                }
            }
        }
    }
}

pub static CodePagesTest_Sorted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodePagesTest_Sorted_Test_test_info_() {
    *CodePagesTest_Sorted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7100);
        string::ctor_0(t_1.p(), c"CodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Sorted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-pages-unittest.cc".as_ptr(),
                486,
            ),
            unique_ptr_7100::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodePagesTest_Sorted_Test>>(TestFactoryImpl::<
                    CodePagesTest_Sorted_Test,
                >::internal_new_e04cf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodePagesTest_Sorted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTest_Sorted_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CodePagesTest_Sorted_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: MemoryRange, b: MemoryRange) -> bool { a.start < b.start }
}
