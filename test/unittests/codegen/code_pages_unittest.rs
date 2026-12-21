// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-pages-unittest.cc

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::undefined;
use crate::include::v8_unwinder::{MemoryRange, RegisterState};
use crate::lib::algorithm::find_if;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, AtomicPtr, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrCodePagesTestCodePagesCorrectContentsTest,
    UniquePtrCodePagesTestCodeRangeCorrectContentsTest, UniquePtrCodePagesTestLargeCodeObjectTest,
    UniquePtrCodePagesTestLargeCodeObjectWithSignalHandlerTest, UniquePtrCodePagesTestOptimizedCodeWithCodePagesTest,
    UniquePtrCodePagesTestOptimizedCodeWithCodeRangeTest, UniquePtrCodePagesTestSortedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::check_not_null;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::AllocationSpace;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, handle};
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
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
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::lib::algorithm::is_sorted;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_u32, cmp_helper_ne_memory_range,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_gt, expect_le,
    expect_le_4, expect_true, expect_true_2, expect_true_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const HAVE_CODE_PAGES: bool = false;

pub static FOO_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n  function foo%d(a, b) {\n    let x = a * b;\n    let y = x ^ b;\n    let z = y / a;\n    return x + y - z;\n  };\n  %%PrepareFunctionForOptimization(foo%d);\n  foo%d(1, 2);\n  foo%d(1, 2);\n  %%OptimizeFunctionOnNextCall(foo%d);\n  foo%d(1, 2);\n".as_ptr()));

pub unsafe fn get_foo_code(ret: Ptr<string>, n: i32) {
    let max_size: usize = 512;
    rt::local!(foo_replaced, [i8; 512]);
    expect_le_4!(
        n.p(),
        Ptr::to(&mut 999999),
        c"n",
        c"999999",
        c"../../test/unittests/codegen/code-pages-unittest.cc",
        52
    );
    rt::snprintf(foo_replaced.cast::<i8>(), max_size, *FOO_SOURCE.p(), rt::va!(n, n, n, n, n, n));
    *ret.m() = string::with_value(foo_replaced.cast(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn pages_has_exact_page(
    pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    search_page: usize,
) -> bool {
    let addr = Ptr::new(search_page as *mut rt::c_void);
    let it = find_if::<_, MemoryRange, _>(pages.begin_mut(), pages.end_mut(), move |r: MemoryRange| r.start == addr);
    !eq_wrap_iter(it, pages.end_mut())
}

pub unsafe fn pages_has_exact_page_with_size(
    pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    search_page: usize,
    size: usize,
) -> bool {
    let addr = Ptr::new(search_page as *mut rt::c_void);
    let it = find_if::<_, MemoryRange, _>(pages.begin_mut(), pages.end_mut(), move |r: MemoryRange| {
        r.start == addr && r.length_in_bytes == size
    });
    !eq_wrap_iter(it, pages.end_mut())
}

pub unsafe fn pages_contains_range(
    pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    search_address: usize,
    size: usize,
) -> bool {
    let addr = Ptr::new(search_address as *mut u8);
    let it = find_if::<_, MemoryRange, _>(pages.begin_mut(), pages.end_mut(), move |r: MemoryRange| -> bool {
        let page_start = r.start.cast::<u8>();
        let page_end = page_start.add(r.length_in_bytes);
        addr >= page_start && addr.add(size) <= page_end
    });
    !eq_wrap_iter(it, pages.end_mut())
}

pub unsafe fn pages_contains_address(
    pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    search_address: usize,
) -> bool {
    pages_contains_range(pages, search_address, 0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestCodeRangeCorrectContentsTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestCodeRangeCorrectContentsTest, base: TestWithContext);

impl CodePagesTestCodeRangeCorrectContentsTest {
    pub unsafe fn test_body(&self) {
        if !TestWithIsolate::i_isolate(self).requires_code_range() {
            return;
        }
        let pages = TestWithIsolate::i_isolate(self).get_code_pages();
        let code_region = TestWithIsolate::i_isolate(self).heap_mut().code_region();
        expect_true!(
            !code_region.is_empty(),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"!code_region.is_empty()",
            103
        );
        // We should only have the code range and the embedded code range.
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut pages.size()),
            u32,
            usize,
            c"2u",
            c"pages->size()",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            105
        );
        expect_true!(
            pages_has_exact_page_with_size(pages, code_region.begin(), code_region.size()),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"PagesHasExactPage(pages, code_region.begin(), code_region.size())",
            107
        );
        expect_true!(pages_has_exact_page_with_size(pages, Isolate::current_embedded_blob_code().raw() as usize, Isolate::current_embedded_blob_code_size() as usize), c"../../test/unittests/codegen/code-pages-unittest.cc", c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->CurrentEmbeddedBlobCode()), i_isolate()->CurrentEmbeddedBlobCodeSize())", 110);
        if TestWithIsolate::i_isolate(self).is_short_builtin_calls_enabled() {
            // In this case embedded blob code must be included via code_region.
            expect_true_2!(pages_contains_range(pages, TestWithIsolate::i_isolate(self).embedded_blob_code().raw() as usize, TestWithIsolate::i_isolate(self).embedded_blob_code_size() as usize), c"../../test/unittests/codegen/code-pages-unittest.cc", c"PagesContainsRange( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())", 115);
        } else {
            expect_true_2!(pages_has_exact_page_with_size(pages, TestWithIsolate::i_isolate(self).embedded_blob_code().raw() as usize, TestWithIsolate::i_isolate(self).embedded_blob_code_size() as usize), c"../../test/unittests/codegen/code-pages-unittest.cc", c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())", 119);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeRangeCorrectContents".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 97), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestCodeRangeCorrectContentsTest>(TestFactoryImpl::<CodePagesTestCodeRangeCorrectContentsTest>::new_code_pages_test_code_range_correct_contents_test())).0).release().cast())
    };
}

impl CodePagesTestCodeRangeCorrectContentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_PAGES_TEST_CODE_RANGE_CORRECT_CONTENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: CodePagesTestCodeRangeCorrectContentsTestVtable {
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
pub struct CodePagesTestCodePagesCorrectContentsTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestCodePagesCorrectContentsTest, base: TestWithContext);

impl CodePagesTestCodePagesCorrectContentsTest {
    pub unsafe fn test_body(&self) {
        if !HAVE_CODE_PAGES {
            return;
        }
        let pages = TestWithIsolate::i_isolate(self).get_code_pages();
        // There might be other pages already.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_usize_u32(c"pages->size()".p(), c"1u".p(), Ptr::to(&mut pages.size()), Ptr::to(&mut 1)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                        128,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let code_region = TestWithIsolate::i_isolate(self).heap_mut().code_region();
        expect_true!(
            code_region.is_empty(),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"code_region.is_empty()",
            131
        );
        // We should have the embedded code range even when there is no regular code
        // range.
        expect_true_2!(pages_has_exact_page_with_size(pages, TestWithIsolate::i_isolate(self).embedded_blob_code().raw() as usize, TestWithIsolate::i_isolate(self).embedded_blob_code_size() as usize), c"../../test/unittests/codegen/code-pages-unittest.cc", c"PagesHasExactPage( pages, reinterpret_cast<Address>(i_isolate()->embedded_blob_code()), i_isolate()->embedded_blob_code_size())", 137);
    }
}

pub static CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_code_pages_correct_contents_test_test_info() {
    *CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodePagesCorrectContents".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 123), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestCodePagesCorrectContentsTest>(TestFactoryImpl::<CodePagesTestCodePagesCorrectContentsTest>::new_code_pages_test_code_pages_correct_contents_test())).0).release().cast())
    };
}

impl CodePagesTestCodePagesCorrectContentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_PAGES_TEST_CODE_PAGES_CORRECT_CONTENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: CodePagesTestCodePagesCorrectContentsTestVtable {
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
pub struct CodePagesTestOptimizedCodeWithCodeRangeTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestOptimizedCodeWithCodeRangeTest, base: TestWithContext);

impl CodePagesTestOptimizedCodeWithCodeRangeTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        if !TestWithIsolate::i_isolate(self).requires_code_range() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(string, foo_str = get_foo_code(1));
        TestWithIsolate::run_js(self, foo_str.c_str());
        let local_foo = Local::<Function>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"foo1".p()))),
            )
            .to_local_checked(),
        );
        let foo = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            local_foo.deref(),
        ));
        let code = foo.code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)));
        // We don't produce optimized code when run with --no-turbofan and
        // --no-maglev.
        if !code.is_optimized_code() {
            return;
        }
        let foo_code = code.instruction_stream();
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space(foo_code.base, AllocationSpace::CODE_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpace(foo_code, CODE_SPACE)",
            159
        );
        let pages = TestWithIsolate::i_isolate(self).get_code_pages();
        expect_true_2!(
            pages_contains_address(pages, foo_code.base.address()),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"PagesContainsAddress(pages, foo_code.address())",
            162
        );
    }
}

pub static CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_optimized_code_with_code_range_test_test_info() {
    *CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptimizedCodeWithCodeRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 140)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 140), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 140), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestOptimizedCodeWithCodeRangeTest>(TestFactoryImpl::<CodePagesTestOptimizedCodeWithCodeRangeTest>::new_code_pages_test_optimized_code_with_code_range_test())).0).release().cast())
    };
}

impl CodePagesTestOptimizedCodeWithCodeRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: CodePagesTestOptimizedCodeWithCodeRangeTestVtable {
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
pub struct CodePagesTestOptimizedCodeWithCodePagesTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestOptimizedCodeWithCodePagesTest, base: TestWithContext);

impl CodePagesTestOptimizedCodeWithCodePagesTest {
    pub unsafe fn test_body(&self) {
        if !HAVE_CODE_PAGES {
            return;
        }
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        V8_FLAGS.allow_natives_syntax.set(true);
        let mut created_page: Ptr<rt::c_void> = Ptr::null();
        let mut num_foos_created: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let mut num_code_pages: usize = 0;
            let mut initial_num_code_pages: usize = 0;
            // Keep generating new code until a new code page is added to the list.
            for n in 0..999999i32 {
                // Compile and optimize the code and get a reference to it.
                rt::object!(string, foo_str = get_foo_code(n));
                rt::local!(foo_name, [i8; 10]);
                rt::snprintf(foo_name.cast::<i8>(), rt::len(foo_name), c"foo%d".p(), rt::va!(n));
                TestWithIsolate::run_js(self, foo_str.c_str());
                let local_foo =
                    Local::<Function>::cast(
                        Ptr::to(&mut self.context().global().get(
                            self.context(),
                            Local::from_local(TestWithIsolate::new_string(self, foo_name.cast())),
                        ))
                        .to_local_checked(),
                    );
                let foo = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
                    Utils::open_direct_handle_function(local_foo.deref()),
                );
                // If there is baseline code, check that it's only due to
                // --always-sparkplug (if this check fails, we'll have to re-think this
                // test).
                if foo.shared().has_baseline_code() {
                    expect_true_5!(
                        V8_FLAGS.always_sparkplug,
                        c"../../test/unittests/codegen/code-pages-unittest.cc",
                        c"v8_flags.always_sparkplug",
                        200
                    );
                    return;
                }
                let code = foo.code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)));
                // We don't produce optimized code when run with --no-turbofan and
                // --no-maglev.
                if !code.is_optimized_code() {
                    return;
                }
                let foo_code = code.instruction_stream();
                expect_true!(
                    TestWithIsolate::i_isolate(self).heap_mut().in_space(foo_code.base, AllocationSpace::CODE_SPACE),
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    c"i_isolate()->heap()->InSpace(foo_code, CODE_SPACE)",
                    209
                );
                // Check that the generated code ended up in one of the code pages
                // returned by get_code_pages().
                let foo_code_ptr = Ptr::new(foo_code.base.address() as *mut u8);
                let pages = TestWithIsolate::i_isolate(self).get_code_pages();
                // Wait until after we have created the first function to take the initial
                // number of pages so that this test isn't brittle to irrelevant
                // implementation details.
                if n == 0 {
                    initial_num_code_pages = pages.size();
                }
                num_code_pages = pages.size();
                // Check that the code object was allocation on any of the pages returned
                // by get_code_pages().
                let it =
                    find_if::<_, MemoryRange, _>(pages.begin_mut(), pages.end_mut(), move |r: MemoryRange| -> bool {
                        let page_start = r.start.cast::<u8>();
                        let page_end = page_start.add(r.length_in_bytes);
                        foo_code_ptr >= page_start && foo_code_ptr < page_end
                    });
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_memory_range(c"it".p(), c"pages->end()".p(), it.p(), Ptr::to(&mut pages.end_mut())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                                233,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                // Store the page that was created just for our functions - we expect it
                // to be removed later.
                if num_code_pages > initial_num_code_pages {
                    created_page = it.start;
                    num_foos_created = n + 1;
                    break;
                }
            }
            check_not_null!(created_page, c"(created_page) != nullptr");
        }
        // Now delete all our foos and force a GC and check that the page is removed
        // from the list.
        {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            for n in 0..num_foos_created {
                rt::local!(foo_name, [i8; 10]);
                rt::snprintf(foo_name.cast::<i8>(), rt::len(foo_name), c"foo%d".p(), rt::va!(n));
                self.context()
                    .global()
                    .set(
                        self.context(),
                        Local::from_local(TestWithIsolate::new_string(self, foo_name.cast())),
                        Local::from_local_primitive(undefined(TestWithIsolate::isolate(self))),
                    )
                    .check();
            }
        }
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithIsolate::i_isolate(self).heap_mut()
                )
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
        }
        let pages = TestWithIsolate::i_isolate(self).get_code_pages();
        let it = find_if::<_, MemoryRange, _>(pages.begin_mut(), pages.end_mut(), move |r: MemoryRange| {
            r.start == created_page
        });
        expect_eq_2!(
            it.p(),
            Ptr::to(&mut pages.end_mut()),
            __wrap_iter<Ptr<MemoryRange>>,
            __wrap_iter<Ptr<MemoryRange>>,
            c"it",
            c"pages->end()",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            271
        );
    }
}

pub static CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_optimized_code_with_code_pages_test_test_info() {
    *CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptimizedCodeWithCodePages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 165), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestOptimizedCodeWithCodePagesTest>(TestFactoryImpl::<CodePagesTestOptimizedCodeWithCodePagesTest>::new_code_pages_test_optimized_code_with_code_pages_test())).0).release().cast())
    };
}

impl CodePagesTestOptimizedCodeWithCodePagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_PAGES_TEST_OPTIMIZED_CODE_WITH_CODE_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: CodePagesTestOptimizedCodeWithCodePagesTestVtable {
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
pub struct CodePagesTestLargeCodeObjectTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestLargeCodeObjectTest, base: TestWithContext);

impl CodePagesTestLargeCodeObjectTest {
    pub unsafe fn test_body(&self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        if !TestWithIsolate::i_isolate(self).requires_code_range() && !HAVE_CODE_PAGES {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        expect_gt!(
            instruction_size.p(),
            Ptr::to(&mut MemoryChunkLayout::max_regular_code_object_size()),
            c"instruction_size",
            c"MemoryChunkLayout::MaxRegularCodeObjectSize()",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            283
        );
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(instruction_size as usize * size_of::<u8>()).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = Ptr::null();
        desc.unwinding_info_size = 0;
        desc.origin = Ptr::null();
        let stale_code_address: usize = {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let foo_code: DirectHandle<Code> = {
                rt::local!(
                    t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING)
                );
                <DirectHandle<Code>>::from_handle(t.build())
            };
            let foo_istream = <DirectHandle<InstructionStream>>::with_object(
                foo_code.instruction_stream(),
                TestWithIsolate::i_isolate(self),
            );
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space(foo_istream.deref().base, AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpace(*foo_istream, CODE_LO_SPACE)",
                305
            );
            let pages = TestWithIsolate::i_isolate(self).get_code_pages();
            if TestWithIsolate::i_isolate(self).requires_code_range() {
                expect_true_2!(
                    pages_contains_address(pages, HeapObject::address(&foo_istream)),
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    c"PagesContainsAddress(pages, foo_istream->address())",
                    310
                );
            } else {
                expect_true_2!(
                    pages_has_exact_page(pages, HeapObject::address(&foo_istream)),
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    c"PagesHasExactPage(pages, foo_istream->address())",
                    312
                );
            }
            HeapObject::address(&foo_istream)
        };
        // Delete the large code object.
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithIsolate::i_isolate(self).heap_mut()
                )
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
        }
        expect_true!(
            !TestWithIsolate::i_isolate(self)
                .heap_mut()
                .in_space_slow(stale_code_address, AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"!i_isolate()->heap()->InSpaceSlow(stale_code_address, CODE_LO_SPACE)",
            326
        );
        // Check that it was removed from CodePages.
        let pages = TestWithIsolate::i_isolate(self).get_code_pages();
        expect_true_2!(
            !pages_has_exact_page(pages, stale_code_address),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"!PagesHasExactPage(pages, stale_code_address)",
            330
        );
    }
}

pub static CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_large_code_object_test_test_info() {
    *CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LargeCodeObject".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    274,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                274,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                274,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestLargeCodeObjectTest>(
                    TestFactoryImpl::<CodePagesTestLargeCodeObjectTest>::new_code_pages_test_large_code_object_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodePagesTestLargeCodeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_PAGES_TEST_LARGE_CODE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: CodePagesTestLargeCodeObjectTestVtable {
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

pub const BUF_SIZE: usize = v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE;

pub static BUF_SIZE_STATIC: rt::Const<usize> = rt::Const::new(BUF_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSender {
    pub base: Sampler,
    pub sample_semaphore: Semaphore,
    pub code_pages_copy: AtomicPtr<Ptr<MemoryRange>>,
}

rt::derives!(SignalSender, base: Sampler);

impl SignalSender {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SIGNAL_SENDER_VTABLE));
        self.sample_semaphore.destroy();
        Sampler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>) {
        Sampler::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(SIGNAL_SENDER_VTABLE));
        self.sample_semaphore.construct(0);
        self.m().code_pages_copy = AtomicPtr::<Ptr<MemoryRange>>::from_value(Ptr::null());
    }

    /// Called during the signal/thread suspension.
    #[inline]
    pub unsafe fn sample_stack(&self, regs: Ptr<RegisterState>) {
        let code_pages_copy = self.code_pages_copy.load(MEMORY_ORDER_SEQ_CST);
        check_not_null!(code_pages_copy, c"(code_pages_copy) != nullptr");
        let num_pages = self.isolate.copy_code_pages(BUF_SIZE, code_pages_copy);
        expect_le!(
            num_pages.p(),
            BUF_SIZE_STATIC.p(),
            c"num_pages",
            c"kBufSize",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            344
        );
        self.sample_semaphore.signal();
    }

    /// Called on the sampling thread to trigger a sample. Blocks until the sample
    /// is finished.
    #[inline]
    pub unsafe fn sample_into_vector(&self, output_buffer: Ptr<MemoryRange>) {
        self.code_pages_copy.store(output_buffer, MEMORY_ORDER_SEQ_CST);
        self.do_sample();
        self.sample_semaphore.wait();
        self.code_pages_copy.store(Ptr::null(), MEMORY_ORDER_SEQ_CST);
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
    unsafe fn destroy(this: *mut SignalSender) { SignalSender::destroy(&*this) }
}

pub static SIGNAL_SENDER_VTABLE: rt::Const<(rt::VTable<SignalSenderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SignalSenderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        sample_stack: |p0, p1| unsafe { (*p0).sample_stack(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingThread {
    pub base: Thread,
    pub running: AtomicBool,
    pub signal_sender: Ptr<SignalSender>,
    pub code_pages_copy: [MemoryRange; BUF_SIZE],
}

rt::derives!(SamplingThread, base: Thread);

impl SamplingThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, signal_sender: Ptr<SignalSender>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"SamplingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_THREAD_VTABLE));
        self.m().running = AtomicBool::from_value(true);
        self.m().signal_sender = signal_sender;
        rt::construct_array(self.code_pages_copy.p().cast::<MemoryRange>(), rt::len(self.code_pages_copy.p()), |e_1| {
            *e_1.m() = MemoryRange::new()
        });
    }

    /// Blocks until a sample is taken.
    #[inline]
    pub unsafe fn trigger_sample(&self) { self.signal_sender.sample_into_vector(self.code_pages_copy.p().cast()); }

    #[inline]
    pub unsafe fn run(&self) {
        while AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.running, MEMORY_ORDER_SEQ_CST) {
            self.trigger_sample();
        }
    }

    /// Called from the main thread. Blocks until a sample is taken. Not
    /// thread-safe so do not call while this thread is running.
    #[inline]
    pub unsafe fn do_synchronous_sample(
        ret: Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
        isolate: Ptr<v8_isolate::Isolate>,
    ) {
        rt::local!(code_pages_copy, [MemoryRange; BUF_SIZE]);
        rt::construct_array(code_pages_copy.cast::<MemoryRange>(), rt::len(code_pages_copy), |e_1| {
            *e_1.m() = MemoryRange::new()
        });
        let num_pages = isolate.copy_code_pages(BUF_SIZE, code_pages_copy.cast());
        expect_le!(
            num_pages.p(),
            BUF_SIZE_STATIC.p(),
            c"num_pages",
            c"kBufSize",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            382
        );
        *ret.m() =
            vector::with_first_first(code_pages_copy.cast(), code_pages_copy.cast::<MemoryRange>().add(num_pages));
    }

    #[inline]
    pub unsafe fn stop(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.running, false, MEMORY_ORDER_SEQ_CST);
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
    unsafe fn destroy(this: *mut SamplingThread) { SamplingThread::destroy(&*this) }
}

pub static SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<SamplingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SamplingThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodePagesTestLargeCodeObjectWithSignalHandlerTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestLargeCodeObjectWithSignalHandlerTest, base: TestWithContext);

impl CodePagesTestLargeCodeObjectWithSignalHandlerTest {
    pub unsafe fn test_body(&self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        if !TestWithIsolate::i_isolate(self).requires_code_range() && !HAVE_CODE_PAGES {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        expect_gt!(
            instruction_size.p(),
            Ptr::to(&mut MemoryChunkLayout::max_regular_code_object_size()),
            c"instruction_size",
            c"MemoryChunkLayout::MaxRegularCodeObjectSize()",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            413
        );
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(instruction_size as usize * size_of::<u8>()).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = Ptr::null();
        desc.unwinding_info_size = 0;
        desc.origin = Ptr::null();
        rt::object!(signal_sender = SignalSender::construct(TestWithIsolate::isolate(self)));
        signal_sender.start();
        // Take an initial sample.
        rt::object!(vector<MemoryRange, allocator<MemoryRange>>, mut initial_pages = SamplingThread::do_synchronous_sample(TestWithIsolate::isolate(self)));
        rt::object!(sampling_thread = SamplingThread::construct(signal_sender));
        sampling_thread.start_synchronously();
        let stale_code_address: usize = {
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let foo_code: DirectHandle<Code> = {
                rt::local!(
                    t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING)
                );
                <DirectHandle<Code>>::from_handle(t.build())
            };
            let foo_istream = <DirectHandle<InstructionStream>>::with_object(
                foo_code.instruction_stream(),
                TestWithIsolate::i_isolate(self),
            );
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space(foo_istream.deref().base, AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpace(*foo_istream, CODE_LO_SPACE)",
                444
            );
            // Do a synchronous sample to ensure that we capture the state with the
            // extra code page.
            sampling_thread.stop();
            sampling_thread.join();
            // Check that the page was added.
            rt::object!(vector<MemoryRange, allocator<MemoryRange>>, mut pages = SamplingThread::do_synchronous_sample(TestWithIsolate::isolate(self)));
            if TestWithIsolate::i_isolate(self).requires_code_range() {
                expect_true_2!(
                    pages_contains_address(pages.p(), HeapObject::address(&foo_istream)),
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    c"PagesContainsAddress(&pages, foo_istream->address())",
                    455
                );
            } else {
                expect_true_2!(
                    pages_has_exact_page(pages.p(), HeapObject::address(&foo_istream)),
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    c"PagesHasExactPage(&pages, foo_istream->address())",
                    457
                );
            }
            HeapObject::address(&foo_istream)
        };
        // Start async sampling again to detect threading issues.
        sampling_thread.start_synchronously();
        // Delete the large code object.
        {
            // The resource may not be reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithIsolate::i_isolate(self).heap_mut()
                )
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
        }
        expect_true!(
            !TestWithIsolate::i_isolate(self)
                .heap_mut()
                .in_space_slow(stale_code_address, AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"!i_isolate()->heap()->InSpaceSlow(stale_code_address, CODE_LO_SPACE)",
            474
        );
        sampling_thread.stop();
        sampling_thread.join();
        rt::object!(vector<MemoryRange, allocator<MemoryRange>>, mut pages = SamplingThread::do_synchronous_sample(TestWithIsolate::isolate(self)));
        expect_true!(
            !pages_has_exact_page(pages.p(), stale_code_address),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"!PagesHasExactPage(&pages, stale_code_address)",
            481
        );
        signal_sender.stop();
    }
}

pub static CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_pages_test_large_code_object_with_signal_handler_test_test_info() {
    *CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeCodeObjectWithSignalHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 395)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 395), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-pages-unittest.cc".p(), 395), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestLargeCodeObjectWithSignalHandlerTest>(TestFactoryImpl::<CodePagesTestLargeCodeObjectWithSignalHandlerTest>::new_code_pages_test_large_code_object_with_signal_handler_test())).0).release().cast())
    };
}

impl CodePagesTestLargeCodeObjectWithSignalHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_PAGES_TEST_LARGE_CODE_OBJECT_WITH_SIGNAL_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: CodePagesTestLargeCodeObjectWithSignalHandlerTestVtable {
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
pub struct CodePagesTestSortedTest {
    pub base: TestWithContext,
}

rt::derives!(CodePagesTestSortedTest, base: TestWithContext);

impl CodePagesTestSortedTest {
    pub unsafe fn test_body(&self) {
        // We don't want incremental marking to start which could cause the code to
        // not be collected on the collect_garbage() call.
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        if !TestWithIsolate::i_isolate(self).requires_code_range() && !HAVE_CODE_PAGES {
            return;
        }
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        expect_gt!(
            instruction_size.p(),
            Ptr::to(&mut MemoryChunkLayout::max_regular_code_object_size()),
            c"instruction_size",
            c"MemoryChunkLayout::MaxRegularCodeObjectSize()",
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            495
        );
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(instruction_size as usize * size_of::<u8>()).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = Ptr::null();
        desc.unwinding_info_size = 0;
        desc.origin = Ptr::null();
        // Take an initial sample.
        rt::object!(vector<MemoryRange, allocator<MemoryRange>>, mut initial_pages = SamplingThread::do_synchronous_sample(TestWithIsolate::isolate(self)));
        let initial_num_pages = initial_pages.size();
        let compare = |a: MemoryRange, b: MemoryRange| a.start < b.start;
        let _outer_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let code1: Handle_2<InstructionStream> = {
            rt::local!(t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING));
            handle::<_, Handle_2<InstructionStream>>(t.build().instruction_stream(), TestWithIsolate::i_isolate(self))
        };
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space(code1.deref().base, AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpace(*code1, CODE_LO_SPACE)",
            526
        );
        let mut code3: Handle_2<InstructionStream>;
        let code2_address: usize;
        {
            rt::scoped!(HandleScope, scope = HandleScope::new(TestWithIsolate::i_isolate(self)));
            // Create three large code objects, we'll delete the middle one and check
            // everything is still sorted.
            let code2: DirectHandle<InstructionStream> = {
                rt::local!(
                    t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING)
                );
                <DirectHandle<InstructionStream>>::with_object(
                    t.build().instruction_stream(),
                    TestWithIsolate::i_isolate(self),
                )
            };
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space(code2.deref().base, AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpace(*code2, CODE_LO_SPACE)",
                538
            );
            {
                rt::local!(
                    t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING)
                );
                code3 = handle::<_, Handle_2<InstructionStream>>(
                    t.build().instruction_stream(),
                    TestWithIsolate::i_isolate(self),
                );
            }
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space(code3.deref().base, AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpace(*code3, CODE_LO_SPACE)",
                544
            );
            code2_address = HeapObject::address(&code2);
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space_slow(code1.address(), AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)",
                548
            );
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space_slow(HeapObject::address(&code2), AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpaceSlow(code2->address(), CODE_LO_SPACE)",
                550
            );
            expect_true!(
                TestWithIsolate::i_isolate(self)
                    .heap_mut()
                    .in_space_slow(code3.address(), AllocationSpace::CODE_LO_SPACE),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)",
                552
            );
            // Check that the pages were added.
            rt::object!(vector<MemoryRange, allocator<MemoryRange>>, mut pages = SamplingThread::do_synchronous_sample(TestWithIsolate::isolate(self)));
            if TestWithIsolate::i_isolate(self).requires_code_range() {
                expect_eq_2!(
                    Ptr::to(&mut pages.size()),
                    initial_num_pages.p(),
                    usize,
                    usize,
                    c"pages.size()",
                    c"initial_num_pages",
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    558
                );
            } else {
                expect_eq_2!(
                    Ptr::to(&mut pages.size()),
                    Ptr::to(&mut initial_num_pages.wrapping_add(3)),
                    usize,
                    usize,
                    c"pages.size()",
                    c"initial_num_pages + 3",
                    c"../../test/unittests/codegen/code-pages-unittest.cc",
                    560
                );
            }
            expect_true!(
                is_sorted(pages.begin_mut(), pages.end_mut(), compare),
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                c"std::is_sorted(pages.begin(), pages.end(), compare)",
                563
            );
            code3 = scope.close_and_escape(code3);
        }
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space_slow(code1.address(), AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)",
            568
        );
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space_slow(code2_address, AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpaceSlow(code2_address, CODE_LO_SPACE)",
            569
        );
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space_slow(code3.address(), AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)",
            571
        );
        // Delete code2.
        {
            // The resource may not be reclaimed because of conservative stack
            // scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithIsolate::i_isolate(self).heap_mut()
                )
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
        }
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space_slow(code1.address(), AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpaceSlow(code1->address(), CODE_LO_SPACE)",
            581
        );
        expect_true!(
            !TestWithIsolate::i_isolate(self).heap_mut().in_space_slow(code2_address, AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"!i_isolate()->heap()->InSpaceSlow(code2_address, CODE_LO_SPACE)",
            583
        );
        expect_true!(
            TestWithIsolate::i_isolate(self).heap_mut().in_space_slow(code3.address(), AllocationSpace::CODE_LO_SPACE),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"i_isolate()->heap()->InSpaceSlow(code3->address(), CODE_LO_SPACE)",
            585
        );
        rt::object!(vector<MemoryRange, allocator<MemoryRange>>, mut pages = SamplingThread::do_synchronous_sample(TestWithIsolate::isolate(self)));
        if TestWithIsolate::i_isolate(self).requires_code_range() {
            expect_eq_2!(
                Ptr::to(&mut pages.size()),
                initial_num_pages.p(),
                usize,
                usize,
                c"pages.size()",
                c"initial_num_pages",
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                590
            );
        } else {
            expect_eq_2!(
                Ptr::to(&mut pages.size()),
                Ptr::to(&mut initial_num_pages.wrapping_add(2)),
                usize,
                usize,
                c"pages.size()",
                c"initial_num_pages + 2",
                c"../../test/unittests/codegen/code-pages-unittest.cc",
                592
            );
        }
        expect_true_2!(
            is_sorted(pages.begin_mut(), pages.end_mut(), compare),
            c"../../test/unittests/codegen/code-pages-unittest.cc",
            c"std::is_sorted(pages.begin(), pages.end(), compare)",
            594
        );
    }
}

pub static CODE_PAGES_TEST_SORTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_pages_test_sorted_test_test_info() {
    *CODE_PAGES_TEST_SORTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodePagesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Sorted".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    486,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                486,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-pages-unittest.cc".p(),
                486,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodePagesTestSortedTest>(TestFactoryImpl::<
                    CodePagesTestSortedTest,
                >::new_code_pages_test_sorted_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodePagesTestSortedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_PAGES_TEST_SORTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: CodePagesTestSortedTestVtable {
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
