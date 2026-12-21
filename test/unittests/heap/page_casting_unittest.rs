// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/page-casting-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrPageCastingTestNewSpacePageTest, UniquePtrPageCastingTestNullCastsTest,
    UniquePtrPageCastingTestOldSpacePageTest, UniquePtrPageCastingTestReadOnlyPageTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage};
use crate::src::heap::normal_page::{CastTraitsNormalPage, NormalPage};
use crate::src::heap::read_only_spaces::{CastTraitsReadOnlyPage, ReadOnlyPage};
use crate::src::objects::casting::{
    AllowFromWithPage, checked_cast_2, checked_cast_base_page, checked_cast_base_page_const, checked_cast_const,
    is_base_page_mut, is_mut, sbx_cast_2, sbx_cast_const, sbx_cast_ptr, sbx_cast_ptr_const, try_cast_base_page,
    try_cast_base_page_const, try_cast_ptr, try_cast_ptr_const,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn check_null_casts<PageType: Copy, T: Copy>()
where
    T: AllowFromWithPage,
{
    let base_page_ptr: Ptr<BasePage> = Ptr::null();
    let const_base_page_ptr = base_page_ptr;
    expect_false!(
        is_base_page_mut::<T>(base_page_ptr),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<PageType>(base_page_ptr)",
        20
    );
    expect_false!(
        is_base_page_mut::<T>(base_page_ptr),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<const PageType>(base_page_ptr)",
        21
    );
    let mut out_ro_page = Ptr::<PageType>::null();
    let mut const_out_ro_page = Ptr::<PageType>::null();
    expect_false!(
        try_cast_base_page::<_, T>(base_page_ptr, out_ro_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<PageType>(base_page_ptr, &out_ro_page)",
        24
    );
    expect_false!(
        try_cast_base_page::<_, T>(base_page_ptr, const_out_ro_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)",
        25
    );
    sbx_cast_ptr::<PageType, _, T>(base_page_ptr);
    sbx_cast_ptr::<PageType, _, T>(base_page_ptr);
    sbx_cast_ptr_const::<PageType, T>(const_base_page_ptr);
    checked_cast_base_page::<PageType, T>(base_page_ptr);
    checked_cast_base_page::<PageType, T>(base_page_ptr);
    checked_cast_base_page_const::<PageType, T>(const_base_page_ptr);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestNullCastsTest {
    pub base: TestWithContext,
}

rt::derives!(PageCastingTestNullCastsTest, base: TestWithContext);

impl PageCastingTestNullCastsTest {
    pub unsafe fn test_body(&self) {
        check_null_casts::<ReadOnlyPage, CastTraitsReadOnlyPage>();
        check_null_casts::<MutablePage, CastTraitsMutablePage>();
        check_null_casts::<NormalPage, CastTraitsNormalPage>();
        check_null_casts::<LargePage, CastTraitsLargePage>();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageCastingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NullCasts".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    37,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                37,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                37,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageCastingTestNullCastsTest>(
                    TestFactoryImpl::<PageCastingTestNullCastsTest>::new_page_casting_test_null_casts_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageCastingTestNullCastsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_CASTING_TEST_NULL_CASTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestNullCastsTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub delete: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub set_up: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub tear_down: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub test_body: unsafe fn(*mut PageCastingTestNullCastsTest),
    pub setup: unsafe fn(*mut PageCastingTestNullCastsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_NULL_CASTS_TEST_VTABLE: rt::Const<(rt::VTable<PageCastingTestNullCastsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageCastingTestNullCastsTestVtable {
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

pub unsafe fn expect_allowed_cast<PageType: Copy, T: Copy>(base_page_ptr: Ptr<BasePage>)
where
    T: AllowFromWithPage,
{
    let const_base_page_ptr = base_page_ptr;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    expect_true!(
        is_base_page_mut::<T>(base_page_ptr),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<PageType>(base_page_ptr)",
        51
    );
    expect_true!(
        is_mut::<T>(base_page_ref),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<PageType>(base_page_ref)",
        52
    );
    expect_true!(
        is_base_page_mut::<T>(base_page_ptr),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<const PageType>(base_page_ptr)",
        53
    );
    expect_true!(
        is_mut::<T>(base_page_ref),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<const PageType>(base_page_ref)",
        54
    );
    let mut out_ro_page = Ptr::<PageType>::null();
    let mut const_out_ro_page = Ptr::<PageType>::null();
    expect_true!(
        try_cast_base_page::<_, T>(base_page_ptr, out_ro_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<PageType>(base_page_ptr, &out_ro_page)",
        57
    );
    expect_true!(
        try_cast_ptr::<_, T>(base_page_ref, out_ro_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<PageType>(base_page_ref, &out_ro_page)",
        58
    );
    expect_true!(
        try_cast_base_page::<_, T>(base_page_ptr, const_out_ro_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(base_page_ptr, &const_out_ro_page)",
        59
    );
    expect_true!(
        try_cast_ptr::<_, T>(base_page_ref, const_out_ro_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(base_page_ref, &const_out_ro_page)",
        60
    );
    sbx_cast_ptr::<PageType, _, T>(base_page_ptr);
    sbx_cast_ptr::<PageType, _, T>(base_page_ptr);
    sbx_cast_ptr_const::<PageType, T>(const_base_page_ptr);
    sbx_cast_2::<PageType, T>(base_page_ref);
    sbx_cast_2::<PageType, T>(base_page_ref);
    sbx_cast_const::<PageType, T>(const_base_page_ref);
    checked_cast_base_page::<PageType, T>(base_page_ptr);
    checked_cast_base_page::<PageType, T>(base_page_ptr);
    checked_cast_base_page_const::<PageType, T>(const_base_page_ptr);
    checked_cast_2::<PageType, T>(base_page_ref);
    checked_cast_2::<PageType, T>(base_page_ref);
    checked_cast_const::<PageType, T>(const_base_page_ref);
}

pub unsafe fn expect_prohibited_cast<PageType: Copy, T: Copy>(base_page_ptr: Ptr<BasePage>)
where
    T: AllowFromWithPage,
{
    let const_base_page_ptr = base_page_ptr;
    let base_page_ref = base_page_ptr;
    let const_base_page_ref = const_base_page_ptr;
    expect_false!(
        is_base_page_mut::<T>(base_page_ptr),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<PageType>(base_page_ptr)",
        88
    );
    expect_false!(
        is_mut::<T>(base_page_ref),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<PageType>(base_page_ref)",
        89
    );
    expect_false!(
        is_base_page_mut::<T>(base_page_ptr),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<const PageType>(base_page_ptr)",
        90
    );
    expect_false!(
        is_mut::<T>(base_page_ref),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"Is<const PageType>(base_page_ref)",
        91
    );
    let mut out_normal_page = Ptr::<PageType>::null();
    let mut const_out_normal_page = Ptr::<PageType>::null();
    expect_false!(
        try_cast_base_page::<_, T>(base_page_ptr, out_normal_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<PageType>(base_page_ptr, &out_normal_page)",
        94
    );
    expect_false!(
        try_cast_ptr::<_, T>(base_page_ref, out_normal_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<PageType>(base_page_ref, &out_normal_page)",
        95
    );
    expect_false!(
        try_cast_base_page::<_, T>(base_page_ptr, const_out_normal_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(base_page_ptr, &const_out_normal_page)",
        96
    );
    expect_false!(
        try_cast_ptr::<_, T>(base_page_ref, const_out_normal_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(base_page_ref, &const_out_normal_page)",
        97
    );
    expect_false!(
        try_cast_base_page_const::<_, T>(const_base_page_ptr, const_out_normal_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(const_base_page_ptr, &const_out_normal_page)",
        99
    );
    expect_false_2!(
        try_cast_ptr_const::<_, T>(const_base_page_ref, const_out_normal_page.p()),
        c"../../test/unittests/heap/page-casting-unittest.cc",
        c"TryCast<const PageType>(const_base_page_ref, &const_out_normal_page)",
        101
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestReadOnlyPageTest {
    pub base: TestWithContext,
}

rt::derives!(PageCastingTestReadOnlyPageTest, base: TestWithContext);

impl PageCastingTestReadOnlyPageTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let base_page_ptr = MemoryChunk::from_address(heap.read_only_space().first_page_address()).metadata();
        expect_allowed_cast::<ReadOnlyPage, CastTraitsReadOnlyPage>(base_page_ptr);
        expect_prohibited_cast::<MutablePage, CastTraitsMutablePage>(base_page_ptr);
        expect_prohibited_cast::<NormalPage, CastTraitsNormalPage>(base_page_ptr);
        expect_prohibited_cast::<LargePage, CastTraitsLargePage>(base_page_ptr);
    }
}

pub static PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_casting_test_read_only_page_test_test_info() {
    *PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageCastingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReadOnlyPage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    104,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                104,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                104,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageCastingTestReadOnlyPageTest>(
                    TestFactoryImpl::<PageCastingTestReadOnlyPageTest>::new_page_casting_test_read_only_page_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageCastingTestReadOnlyPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestReadOnlyPageTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub delete: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub set_up: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub tear_down: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub test_body: unsafe fn(*mut PageCastingTestReadOnlyPageTest),
    pub setup: unsafe fn(*mut PageCastingTestReadOnlyPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_READ_ONLY_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageCastingTestReadOnlyPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageCastingTestReadOnlyPageTestVtable {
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
pub struct PageCastingTestNewSpacePageTest {
    pub base: TestWithContext,
}

rt::derives!(PageCastingTestNewSpacePageTest, base: TestWithContext);

impl PageCastingTestNewSpacePageTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        if heap.new_space().is_null() {
            return;
        }
        let base_page_ptr = heap.new_space().dyn_first_page_mut().cast::<BasePage>();
        expect_prohibited_cast::<ReadOnlyPage, CastTraitsReadOnlyPage>(base_page_ptr);
        expect_allowed_cast::<MutablePage, CastTraitsMutablePage>(base_page_ptr);
        expect_allowed_cast::<NormalPage, CastTraitsNormalPage>(base_page_ptr);
        expect_prohibited_cast::<LargePage, CastTraitsLargePage>(base_page_ptr);
    }
}

pub static PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_casting_test_new_space_page_test_test_info() {
    *PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageCastingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NewSpacePage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    115,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                115,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                115,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageCastingTestNewSpacePageTest>(
                    TestFactoryImpl::<PageCastingTestNewSpacePageTest>::new_page_casting_test_new_space_page_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageCastingTestNewSpacePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestNewSpacePageTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub delete: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub set_up: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub tear_down: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub test_body: unsafe fn(*mut PageCastingTestNewSpacePageTest),
    pub setup: unsafe fn(*mut PageCastingTestNewSpacePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_NEW_SPACE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageCastingTestNewSpacePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageCastingTestNewSpacePageTestVtable {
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
pub struct PageCastingTestOldSpacePageTest {
    pub base: TestWithContext,
}

rt::derives!(PageCastingTestOldSpacePageTest, base: TestWithContext);

impl PageCastingTestOldSpacePageTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let base_page_ptr = heap.old_space().first_page_mut().cast::<BasePage>();
        expect_prohibited_cast::<ReadOnlyPage, CastTraitsReadOnlyPage>(base_page_ptr);
        expect_allowed_cast::<MutablePage, CastTraitsMutablePage>(base_page_ptr);
        expect_allowed_cast::<NormalPage, CastTraitsNormalPage>(base_page_ptr);
        expect_prohibited_cast::<LargePage, CastTraitsLargePage>(base_page_ptr);
    }
}

pub static PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_page_casting_test_old_space_page_test_test_info() {
    *PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PageCastingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OldSpacePage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    127,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                127,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/page-casting-unittest.cc".p(),
                127,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPageCastingTestOldSpacePageTest>(
                    TestFactoryImpl::<PageCastingTestOldSpacePageTest>::new_page_casting_test_old_space_page_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PageCastingTestOldSpacePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageCastingTestOldSpacePageTestVtable {
    pub destroy: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub delete: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub set_up: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub tear_down: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub test_body: unsafe fn(*mut PageCastingTestOldSpacePageTest),
    pub setup: unsafe fn(*mut PageCastingTestOldSpacePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PAGE_CASTING_TEST_OLD_SPACE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PageCastingTestOldSpacePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageCastingTestOldSpacePageTestVtable {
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
