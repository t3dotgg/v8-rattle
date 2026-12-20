// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/name-trait-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_2,
};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::name_trait::{HeapObjectNameForUnnamedObject, NameTrait, NameTraitBase};
use crate::include::cppgc::name_provider::{HIDDEN_NAME, NO_NAME_DEDUCIBLE, NameProvider};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{
    UniquePtrHeapObjectHeaderNameTestLookupNameThroughGCInfoTest, UniquePtrNameTraitTestCustomNameTest,
    UniquePtrNameTraitTestDefaultNameTest, UniquePtrNameTraitTestInternalNamesHiddenInOfficialBuildTest,
    UniquePtrNameTraitTestNoTypeAvailableTest, UniquePtrNameTraitTestParsingPrettyFunctionTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_heap_object_header_name_test, get_type_id_name_trait_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoName {
    pub vptr: *const rt::Table,
}

impl NoName {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const NO_NAME_VTABLE.0.0.slots as *const rt::Table } }
}

impl New for NoName {
    #[inline(always)]
    unsafe fn new() -> Self { NoName::new() }
}

impl NoName {
    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoNameVtable {
    pub trace: unsafe fn(*const NoName, *mut Visitor),
}

pub static NO_NAME_VTABLE: rt::Const<(rt::VTable<NoNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoNameVtable { trace: NoName::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNoName {
    pub vptr: *const rt::Table,
}

impl OtherNoName {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OTHER_NO_NAME_VTABLE.0.0.slots as *const rt::Table } }
}

impl New for OtherNoName {
    #[inline(always)]
    unsafe fn new() -> Self { OtherNoName::new() }
}

impl OtherNoName {
    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNoNameVtable {
    pub trace: unsafe fn(*const OtherNoName, *mut Visitor),
}

pub static OTHER_NO_NAME_VTABLE: rt::Const<(rt::VTable<OtherNoNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherNoNameVtable { trace: OtherNoName::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithName {
    pub base: NameProvider,
    pub name: *const i8,
}

impl ClassWithName {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self { base: NameProvider::new(), name };
        this.base.vptr = &raw const CLASS_WITH_NAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { (*this).name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithNameVtable {
    pub destroy: unsafe fn(*mut ClassWithName),
    pub delete: unsafe fn(*mut ClassWithName),
    pub get_human_readable_name: unsafe fn(*const ClassWithName) -> *const i8,
}

pub static CLASS_WITH_NAME_VTABLE: rt::Const<(rt::VTable<ClassWithNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassWithNameVtable {
        destroy: ClassWithName::destroy,
        delete: |p0| unsafe {
            ClassWithName::destroy(p0);
            GarbageCollected::<ClassWithName>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: ClassWithName::get_human_readable_name,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest {
    pub base: TestWithHeap,
}

impl NameTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const NAME_TRAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestVtable {
    pub destroy: unsafe fn(*mut NameTraitTest),
    pub delete: unsafe fn(*mut NameTraitTest),
    pub set_up: unsafe fn(*mut NameTraitTest),
    pub tear_down: unsafe fn(*mut NameTraitTest),
    pub test_body: unsafe fn(*mut NameTraitTest),
    pub setup: unsafe fn(*mut NameTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NAME_TRAIT_TEST_VTABLE: rt::Const<(rt::VTable<NameTraitTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTestVtable {
        destroy: NameTraitTest::destroy,
        delete: |p0| unsafe {
            NameTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestInternalNamesHiddenInOfficialBuildTest {
    pub base: NameTraitTest,
}

impl NameTraitTestInternalNamesHiddenInOfficialBuildTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNameTraitTestInternalNamesHiddenInOfficialBuildTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalNamesHiddenInOfficialBuild".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrNameTraitTestInternalNamesHiddenInOfficialBuildTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NameTraitTestInternalNamesHiddenInOfficialBuildTest>>(TestFactoryImplVtable::<NameTraitTestInternalNamesHiddenInOfficialBuildTest>::new_name_trait_test_internal_names_hidden_in_official_build_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTestInternalNamesHiddenInOfficialBuildTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NameTraitTest::construct(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NAME_TRAIT_TEST_INTERNAL_NAMES_HIDDEN_IN_OFFICIAL_BUILD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameTraitTest::destroy(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestInternalNamesHiddenInOfficialBuildTestVtable {
    pub destroy: unsafe fn(*mut NameTraitTestInternalNamesHiddenInOfficialBuildTest),
    pub delete: unsafe fn(*mut NameTraitTestInternalNamesHiddenInOfficialBuildTest),
    pub set_up: unsafe fn(*mut NameTraitTestInternalNamesHiddenInOfficialBuildTest),
    pub tear_down: unsafe fn(*mut NameTraitTestInternalNamesHiddenInOfficialBuildTest),
    pub test_body: unsafe fn(*mut NameTraitTestInternalNamesHiddenInOfficialBuildTest),
    pub setup:
        unsafe fn(*mut NameTraitTestInternalNamesHiddenInOfficialBuildTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NAME_TRAIT_TEST_INTERNAL_NAMES_HIDDEN_IN_OFFICIAL_BUILD_TEST_VTABLE: rt::Const<(
    rt::VTable<NameTraitTestInternalNamesHiddenInOfficialBuildTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTestInternalNamesHiddenInOfficialBuildTestVtable {
        destroy: NameTraitTestInternalNamesHiddenInOfficialBuildTest::destroy,
        delete: |p0| unsafe {
            NameTraitTestInternalNamesHiddenInOfficialBuildTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NameTraitTestInternalNamesHiddenInOfficialBuildTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestDefaultNameTest {
    pub base: NameTraitTest,
}

impl NameTraitTestDefaultNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(&raw mut gtest_ar, c"NameProvider::SupportsCppClassNamesAsObjectNames() ? \"cppgc::internal::(anonymous namespace)::NoName\" : \"InternalNode\"".as_ptr(), c"NameTrait<NoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value".as_ptr(), if NameProvider::supports_cpp_class_names_as_object_names() { c"cppgc::internal::(anonymous namespace)::NoName".as_ptr() } else { c"InternalNode".as_ptr() }, NameTrait::<NoName>::get_name_void_33(std::ptr::null::<rt::c_void>(), HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value);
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(&raw mut gtest_ar, c"NameProvider::SupportsCppClassNamesAsObjectNames() ? \"cppgc::internal::(anonymous namespace)::OtherNoName\" : \"InternalNode\"".as_ptr(), c"NameTrait<OtherNoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value".as_ptr(), if NameProvider::supports_cpp_class_names_as_object_names() { c"cppgc::internal::(anonymous namespace)::OtherNoName".as_ptr() } else { c"InternalNode".as_ptr() }, NameTrait::<OtherNoName>::get_name_void_17(std::ptr::null::<rt::c_void>(), HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value);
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The following ignores `NameProvider::supports_cpp_class_names_as_object_names()`
        // and just always returns the hidden name, independent of the build support.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"InternalNode\"".as_ptr(),
                c"NameTrait<NoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseHiddenName) .value".as_ptr(),
                c"InternalNode".as_ptr(),
                NameTrait::<NoName>::get_name_void_33(
                    std::ptr::null::<rt::c_void>(),
                    HeapObjectNameForUnnamedObject::UseHiddenName,
                )
                .value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"InternalNode\"".as_ptr(),
                c"NameTrait<OtherNoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseHiddenName) .value"
                    .as_ptr(),
                c"InternalNode".as_ptr(),
                NameTrait::<OtherNoName>::get_name_void_17(
                    std::ptr::null::<rt::c_void>(),
                    HeapObjectNameForUnnamedObject::UseHiddenName,
                )
                .value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NAME_TRAIT_TEST_DEFAULT_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_default_name_test_test_info() {
    *NAME_TRAIT_TEST_DEFAULT_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNameTraitTestDefaultNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrNameTraitTestDefaultNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NameTraitTestDefaultNameTest>>(
                    TestFactoryImplVtable::<NameTraitTestDefaultNameTest>::new_name_trait_test_default_name_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTestDefaultNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NameTraitTest::construct(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NAME_TRAIT_TEST_DEFAULT_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameTraitTest::destroy(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestDefaultNameTestVtable {
    pub destroy: unsafe fn(*mut NameTraitTestDefaultNameTest),
    pub delete: unsafe fn(*mut NameTraitTestDefaultNameTest),
    pub set_up: unsafe fn(*mut NameTraitTestDefaultNameTest),
    pub tear_down: unsafe fn(*mut NameTraitTestDefaultNameTest),
    pub test_body: unsafe fn(*mut NameTraitTestDefaultNameTest),
    pub setup: unsafe fn(*mut NameTraitTestDefaultNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NAME_TRAIT_TEST_DEFAULT_NAME_TEST_VTABLE: rt::Const<(rt::VTable<NameTraitTestDefaultNameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NameTraitTestDefaultNameTestVtable {
            destroy: NameTraitTestDefaultNameTest::destroy,
            delete: |p0| unsafe {
                NameTraitTestDefaultNameTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NameTraitTestDefaultNameTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestCustomNameTest {
    pub base: NameTraitTest,
}

impl NameTraitTestCustomNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let with_name = make_garbage_collected_2::<*const [i8; 11], ClassWithName, *const [i8; 11], 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            rt::literal(b"CustomName\0"),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(&raw mut gtest_ar, c"\"CustomName\"".as_ptr(), c"NameTrait<ClassWithName>::GetName( with_name, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value".as_ptr(), c"CustomName".as_ptr(), NameTrait::<ClassWithName>::get_name_void(with_name as *const rt::c_void, HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value);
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"CustomName\"".as_ptr(),
                c"NameTrait<ClassWithName>::GetName( with_name, HeapObjectNameForUnnamedObject::kUseHiddenName) .value"
                    .as_ptr(),
                c"CustomName".as_ptr(),
                NameTrait::<ClassWithName>::get_name_void(
                    with_name as *const rt::c_void,
                    HeapObjectNameForUnnamedObject::UseHiddenName,
                )
                .value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NAME_TRAIT_TEST_CUSTOM_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_custom_name_test_test_info() {
    *NAME_TRAIT_TEST_CUSTOM_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNameTraitTestCustomNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CustomName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrNameTraitTestCustomNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NameTraitTestCustomNameTest>>(
                    TestFactoryImplVtable::<NameTraitTestCustomNameTest>::new_name_trait_test_custom_name_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTestCustomNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NameTraitTest::construct(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NAME_TRAIT_TEST_CUSTOM_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameTraitTest::destroy(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestCustomNameTestVtable {
    pub destroy: unsafe fn(*mut NameTraitTestCustomNameTest),
    pub delete: unsafe fn(*mut NameTraitTestCustomNameTest),
    pub set_up: unsafe fn(*mut NameTraitTestCustomNameTest),
    pub tear_down: unsafe fn(*mut NameTraitTestCustomNameTest),
    pub test_body: unsafe fn(*mut NameTraitTestCustomNameTest),
    pub setup: unsafe fn(*mut NameTraitTestCustomNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NAME_TRAIT_TEST_CUSTOM_NAME_TEST_VTABLE: rt::Const<(rt::VTable<NameTraitTestCustomNameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NameTraitTestCustomNameTestVtable {
            destroy: NameTraitTestCustomNameTest::destroy,
            delete: |p0| unsafe {
                NameTraitTestCustomNameTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NameTraitTestCustomNameTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestNoTypeAvailableTest {
    pub base: NameTraitTest,
}

impl NameTraitTestNoTypeAvailableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let name = NameTraitBase::get_name_from_type_signature(std::ptr::null::<i8>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"NameProvider::kNoNameDeducible".as_ptr(),
                c"name.value".as_ptr(),
                NO_NAME_DEDUCIBLE.p() as *const i8,
                name.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        111,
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
                    assertion_result: AssertionResult::from_bool(name.name_was_hidden),
                    expected_result: false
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
                            __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"name.name_was_hidden".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_no_type_available_test_test_info() {
    *NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNameTraitTestNoTypeAvailableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoTypeAvailable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrNameTraitTestNoTypeAvailableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NameTraitTestNoTypeAvailableTest>>(TestFactoryImplVtable::<NameTraitTestNoTypeAvailableTest>::new_name_trait_test_no_type_available_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTestNoTypeAvailableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NameTraitTest::construct(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameTraitTest::destroy(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestNoTypeAvailableTestVtable {
    pub destroy: unsafe fn(*mut NameTraitTestNoTypeAvailableTest),
    pub delete: unsafe fn(*mut NameTraitTestNoTypeAvailableTest),
    pub set_up: unsafe fn(*mut NameTraitTestNoTypeAvailableTest),
    pub tear_down: unsafe fn(*mut NameTraitTestNoTypeAvailableTest),
    pub test_body: unsafe fn(*mut NameTraitTestNoTypeAvailableTest),
    pub setup: unsafe fn(*mut NameTraitTestNoTypeAvailableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<NameTraitTestNoTypeAvailableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTestNoTypeAvailableTestVtable {
        destroy: NameTraitTestNoTypeAvailableTest::destroy,
        delete: |p0| unsafe {
            NameTraitTestNoTypeAvailableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NameTraitTestNoTypeAvailableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestParsingPrettyFunctionTest {
    pub base: NameTraitTest,
}

impl NameTraitTestParsingPrettyFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test assumes that __PRETTY_FUNCTION__ and friends return a string
        // containing the type as [T = <type>].
        let name = NameTraitBase::get_name_from_type_signature(
            c"Some signature of a method [T = ClassNameInSignature]".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"ClassNameInSignature\"".as_ptr(),
                c"name.value".as_ptr(),
                c"ClassNameInSignature".as_ptr(),
                name.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        120,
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
                    assertion_result: AssertionResult::from_bool(name.name_was_hidden),
                    expected_result: false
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
                            __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"name.name_was_hidden".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // While object names are generally leaky, the test needs to be cleaned up
        // gracefully.
        if !(name.value as *mut i8).is_null() {
            rt::operator_delete(name.value as *mut rt::c_void);
        }
    }
}

pub static NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_parsing_pretty_function_test_test_info() {
    *NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNameTraitTestParsingPrettyFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParsingPrettyFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrNameTraitTestParsingPrettyFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NameTraitTestParsingPrettyFunctionTest>>(TestFactoryImplVtable::<NameTraitTestParsingPrettyFunctionTest>::new_name_trait_test_parsing_pretty_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTestParsingPrettyFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NameTraitTest::construct(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameTraitTest::destroy(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestParsingPrettyFunctionTestVtable {
    pub destroy: unsafe fn(*mut NameTraitTestParsingPrettyFunctionTest),
    pub delete: unsafe fn(*mut NameTraitTestParsingPrettyFunctionTest),
    pub set_up: unsafe fn(*mut NameTraitTestParsingPrettyFunctionTest),
    pub tear_down: unsafe fn(*mut NameTraitTestParsingPrettyFunctionTest),
    pub test_body: unsafe fn(*mut NameTraitTestParsingPrettyFunctionTest),
    pub setup: unsafe fn(*mut NameTraitTestParsingPrettyFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<NameTraitTestParsingPrettyFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTestParsingPrettyFunctionTestVtable {
        destroy: NameTraitTestParsingPrettyFunctionTest::destroy,
        delete: |p0| unsafe {
            NameTraitTestParsingPrettyFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NameTraitTestParsingPrettyFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTest {
    pub base: TestWithHeap,
}

impl HeapObjectHeaderNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const HEAP_OBJECT_HEADER_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_NAME_TEST_VTABLE: rt::Const<(rt::VTable<HeapObjectHeaderNameTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectHeaderNameTestVtable {
            destroy: HeapObjectHeaderNameTest::destroy,
            delete: |p0| unsafe {
                HeapObjectHeaderNameTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTestLookupNameThroughGCInfoTest {
    pub base: HeapObjectHeaderNameTest,
}

impl HeapObjectHeaderNameTestLookupNameThroughGCInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let no_name = make_garbage_collected::<
            NoName,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<NoName, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mut no_name_tuple = HeapObjectHeader::get_name(HeapObjectHeader::from_object(no_name as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"NameProvider::kHiddenName".as_ptr(),
                c"no_name_tuple.value".as_ptr(),
                HIDDEN_NAME.p() as *const i8,
                no_name_tuple.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        132,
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
                    assertion_result: AssertionResult::from_bool(no_name_tuple.name_was_hidden),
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
                            __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"no_name_tuple.name_was_hidden".as_ptr(),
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
        rt::object!(
            class_names_scope = ClassNameAsHeapObjectNameScope::construct(Heap::from(TestWithHeap::get_heap(
                &raw const (*this).base.base
            )) as *mut HeapBase)
        );
        no_name_tuple = HeapObjectHeader::get_name(HeapObjectHeader::from_object(no_name as *mut rt::c_void));
        if NameProvider::supports_cpp_class_names_as_object_names() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_streq(
                    &raw mut gtest_ar,
                    c"\"cppgc::internal::(anonymous namespace)::NoName\"".as_ptr(),
                    c"no_name_tuple.value".as_ptr(),
                    c"cppgc::internal::(anonymous namespace)::NoName".as_ptr(),
                    no_name_tuple.value,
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
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            139,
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
                        assertion_result: AssertionResult::from_bool(no_name_tuple.name_was_hidden),
                        expected_result: false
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
                                __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            140,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_streq(
                    &raw mut gtest_ar,
                    c"NameProvider::kHiddenName".as_ptr(),
                    c"no_name_tuple.value".as_ptr(),
                    HIDDEN_NAME.p() as *const i8,
                    no_name_tuple.value,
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
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            142,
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
                        assertion_result: AssertionResult::from_bool(no_name_tuple.name_was_hidden),
                        expected_result: false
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
                                __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            143,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        let other_no_name = make_garbage_collected::<
            OtherNoName,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<OtherNoName, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let other_no_name_tuple =
            HeapObjectHeader::get_name(HeapObjectHeader::from_object(other_no_name as *mut rt::c_void));
        if NameProvider::supports_cpp_class_names_as_object_names() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_streq(
                    &raw mut gtest_ar,
                    c"\"cppgc::internal::(anonymous namespace)::OtherNoName\"".as_ptr(),
                    c"other_no_name_tuple.value".as_ptr(),
                    c"cppgc::internal::(anonymous namespace)::OtherNoName".as_ptr(),
                    other_no_name_tuple.value,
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
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            152,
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
                        assertion_result: AssertionResult::from_bool(other_no_name_tuple.name_was_hidden),
                        expected_result: false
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
                                __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            153,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"other_no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_streq(
                    &raw mut gtest_ar,
                    c"NameProvider::kHiddenName".as_ptr(),
                    c"other_no_name_tuple.value".as_ptr(),
                    HIDDEN_NAME.p() as *const i8,
                    other_no_name_tuple.value,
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
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            155,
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
                        assertion_result: AssertionResult::from_bool(other_no_name_tuple.name_was_hidden),
                        expected_result: false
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
                                __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size: 54,
                                _of: std::marker::PhantomData,
                            },
                            156,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"other_no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        let class_with_name = make_garbage_collected_2::<*const [i8; 11], ClassWithName, *const [i8; 11], 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            rt::literal(b"CustomName\0"),
        );
        let class_with_name_tuple =
            HeapObjectHeader::get_name(HeapObjectHeader::from_object(class_with_name as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"CustomName\"".as_ptr(),
                c"class_with_name_tuple.value".as_ptr(),
                c"CustomName".as_ptr(),
                class_with_name_tuple.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        163,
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
                    assertion_result: AssertionResult::from_bool(class_with_name_tuple.name_was_hidden),
                    expected_result: false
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
                            __data: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"class_with_name_tuple.name_was_hidden".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_object_header_name_test_lookup_name_through_gc_info_test_test_info() {
    *HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapObjectHeaderNameTestLookupNameThroughGCInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapObjectHeaderNameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupNameThroughGCInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_type_id_heap_object_header_name_test(),
            SuiteApiResolver::<HeapObjectHeaderNameTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<HeapObjectHeaderNameTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrHeapObjectHeaderNameTestLookupNameThroughGCInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapObjectHeaderNameTestLookupNameThroughGCInfoTest>>(TestFactoryImplVtable::<HeapObjectHeaderNameTestLookupNameThroughGCInfoTest>::new_heap_object_header_name_test_lookup_name_through_gc_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderNameTestLookupNameThroughGCInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapObjectHeaderNameTest::construct(this as *mut HeapObjectHeaderNameTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapObjectHeaderNameTest::destroy(this as *mut HeapObjectHeaderNameTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTestLookupNameThroughGCInfoTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderNameTestLookupNameThroughGCInfoTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderNameTestLookupNameThroughGCInfoTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderNameTestLookupNameThroughGCInfoTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderNameTestLookupNameThroughGCInfoTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderNameTestLookupNameThroughGCInfoTest),
    pub setup:
        unsafe fn(*mut HeapObjectHeaderNameTestLookupNameThroughGCInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderNameTestLookupNameThroughGCInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderNameTestLookupNameThroughGCInfoTestVtable {
        destroy: HeapObjectHeaderNameTestLookupNameThroughGCInfoTest::destroy,
        delete: |p0| unsafe {
            HeapObjectHeaderNameTestLookupNameThroughGCInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapObjectHeaderNameTestLookupNameThroughGCInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
