// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/name-trait-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::name_trait::{HeapObjectNameForUnnamedObject, NameTrait, NameTraitBase};
use crate::include::cppgc::name_provider::{HIDDEN_NAME, NO_NAME_DEDUCIBLE, NameProvider};
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{
    UniquePtrHeapObjectHeaderNameTestLookupNameThroughGCInfoTest, UniquePtrNameTraitTestCustomNameTest,
    UniquePtrNameTraitTestDefaultNameTest, UniquePtrNameTraitTestInternalNamesHiddenInOfficialBuildTest,
    UniquePtrNameTraitTestNoTypeAvailableTest, UniquePtrNameTraitTestParsingPrettyFunctionTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::ClassNameAsHeapObjectNameScope;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_heap_object_header_name_test, get_type_id_name_trait_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_streq, expect_streq_2,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoName {
    pub vptr: Ptr<rt::Table>,
}

impl NoName {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(NO_NAME_VTABLE)) } }
}

rt::forward!(NoName as New: new() -> Self = Self::new);

impl NoName {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoNameVtable {
    pub trace: unsafe fn(*const NoName, *mut Visitor),
}

pub static NO_NAME_VTABLE: rt::Const<(rt::VTable<NoNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NoNameVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(NoName as GarbageCollected<NoName>);

rt::forward!(NoName as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNoName {
    pub vptr: Ptr<rt::Table>,
}

impl OtherNoName {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OTHER_NO_NAME_VTABLE)) } }
}

rt::forward!(OtherNoName as New: new() -> Self = Self::new);

impl OtherNoName {
    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNoNameVtable {
    pub trace: unsafe fn(*const OtherNoName, *mut Visitor),
}

pub static OTHER_NO_NAME_VTABLE: rt::Const<(rt::VTable<OtherNoNameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OtherNoNameVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(OtherNoName as GarbageCollected<OtherNoName>);

rt::forward!(OtherNoName as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithName {
    pub base: NameProvider,
    pub name: Ptr<i8>,
}

rt::derives!(ClassWithName, base: NameProvider);

impl ClassWithName {
    #[inline]
    pub unsafe fn destroy(&self) { NameProvider::destroy(self); }

    #[inline]
    pub unsafe fn new(name: Ptr<i8>) -> Self {
        let mut this = Self { base: NameProvider::new(), name };
        this.vptr = Ptr::new(rt::table!(CLASS_WITH_NAME_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { self.name }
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
    type_info: ptr::null(),
    slots: ClassWithNameVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<ClassWithName>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest {
    pub base: TestWithHeap,
}

rt::derives!(NameTraitTest, base: TestWithHeap);

impl NameTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NAME_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NameTraitTestVtable {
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
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTestInternalNamesHiddenInOfficialBuildTest {
    pub base: NameTraitTest,
}

rt::derives!(NameTraitTestInternalNamesHiddenInOfficialBuildTest, base: NameTraitTest);

impl NameTraitTestInternalNamesHiddenInOfficialBuildTest {
    pub unsafe fn test_body(&self) {}
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NameTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalNamesHiddenInOfficialBuild".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 41)).0), get_type_id_name_trait_test(), SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), 41), SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), 41), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNameTraitTestInternalNamesHiddenInOfficialBuildTest>(TestFactoryImpl::<NameTraitTestInternalNamesHiddenInOfficialBuildTest>::new_name_trait_test_internal_names_hidden_in_official_build_test())).0).release().cast())
    };
}

impl NameTraitTestInternalNamesHiddenInOfficialBuildTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NameTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NAME_TRAIT_TEST_INTERNAL_NAMES_HIDDEN_IN_OFFICIAL_BUILD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NameTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NameTraitTestInternalNamesHiddenInOfficialBuildTestVtable {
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
pub struct NameTraitTestDefaultNameTest {
    pub base: NameTraitTest,
}

rt::derives!(NameTraitTestDefaultNameTest, base: NameTraitTest);

impl NameTraitTestDefaultNameTest {
    pub unsafe fn test_body(&self) {
        expect_streq!((if NameProvider::supports_cpp_class_names_as_object_names() { c"cppgc::internal::(anonymous namespace)::NoName".p() } else { c"InternalNode".p() }), NameTrait::<NoName>::get_name_void_8(Ptr::null(), HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value, c"NameProvider::SupportsCppClassNamesAsObjectNames() ? \"cppgc::internal::(anonymous namespace)::NoName\" : \"InternalNode\"", c"NameTrait<NoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value", c"../../test/unittests/heap/cppgc/name-trait-unittest.cc", 65);
        expect_streq!((if NameProvider::supports_cpp_class_names_as_object_names() { c"cppgc::internal::(anonymous namespace)::OtherNoName".p() } else { c"InternalNode".p() }), NameTrait::<OtherNoName>::get_name_void_2(Ptr::null(), HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value, c"NameProvider::SupportsCppClassNamesAsObjectNames() ? \"cppgc::internal::(anonymous namespace)::OtherNoName\" : \"InternalNode\"", c"NameTrait<OtherNoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value", c"../../test/unittests/heap/cppgc/name-trait-unittest.cc", 72);
        // The following ignores `NameProvider::supports_cpp_class_names_as_object_names()`
        // and just always returns the hidden name, independent of the build support.
        expect_streq!(
            c"InternalNode".p(),
            NameTrait::<NoName>::get_name_void_8(Ptr::null(), HeapObjectNameForUnnamedObject::UseHiddenName).value,
            c"\"InternalNode\"",
            c"NameTrait<NoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseHiddenName) .value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            78
        );
        expect_streq_2!(
            c"InternalNode".p(),
            NameTrait::<OtherNoName>::get_name_void_2(Ptr::null(), HeapObjectNameForUnnamedObject::UseHiddenName).value,
            c"\"InternalNode\"",
            c"NameTrait<OtherNoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseHiddenName) .value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            82
        );
    }
}

pub static NAME_TRAIT_TEST_DEFAULT_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_default_name_test_test_info() {
    *NAME_TRAIT_TEST_DEFAULT_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NameTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DefaultName".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    58,
                ))
                .0,
            ),
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                58,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                58,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNameTraitTestDefaultNameTest>(
                    TestFactoryImpl::<NameTraitTestDefaultNameTest>::new_name_trait_test_default_name_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NameTraitTestDefaultNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NameTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NAME_TRAIT_TEST_DEFAULT_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NameTraitTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NameTraitTestDefaultNameTestVtable {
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
pub struct NameTraitTestCustomNameTest {
    pub base: NameTraitTest,
}

rt::derives!(NameTraitTestCustomNameTest, base: NameTraitTest);

impl NameTraitTestCustomNameTest {
    pub unsafe fn test_body(&self) {
        let with_name = make_garbage_collected_4::<ClassWithName, _, _>(
            self.get_allocation_handle(),
            Ptr::new(rt::literal(b"CustomName\0")),
        );
        expect_streq!(c"CustomName".p(), NameTrait::<ClassWithName>::get_name_void(with_name.cast(), HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value, c"\"CustomName\"", c"NameTrait<ClassWithName>::GetName( with_name, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value", c"../../test/unittests/heap/cppgc/name-trait-unittest.cc", 92);
        expect_streq_2!(
            c"CustomName".p(),
            NameTrait::<ClassWithName>::get_name_void(with_name.cast(), HeapObjectNameForUnnamedObject::UseHiddenName)
                .value,
            c"\"CustomName\"",
            c"NameTrait<ClassWithName>::GetName( with_name, HeapObjectNameForUnnamedObject::kUseHiddenName) .value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            96
        );
    }
}

pub static NAME_TRAIT_TEST_CUSTOM_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_custom_name_test_test_info() {
    *NAME_TRAIT_TEST_CUSTOM_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NameTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CustomName".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    85,
                ))
                .0,
            ),
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                85,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                85,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNameTraitTestCustomNameTest>(
                    TestFactoryImpl::<NameTraitTestCustomNameTest>::new_name_trait_test_custom_name_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NameTraitTestCustomNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NameTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NAME_TRAIT_TEST_CUSTOM_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NameTraitTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: NameTraitTestCustomNameTestVtable {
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
pub struct NameTraitTestNoTypeAvailableTest {
    pub base: NameTraitTest,
}

rt::derives!(NameTraitTestNoTypeAvailableTest, base: NameTraitTest);

impl NameTraitTestNoTypeAvailableTest {
    pub unsafe fn test_body(&self) {
        let name = NameTraitBase::get_name_from_type_signature(Ptr::null());
        expect_streq!(
            NO_NAME_DEDUCIBLE.p().cast(),
            name.value,
            c"NameProvider::kNoNameDeducible",
            c"name.value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            111
        );
        expect_false_2!(
            name.name_was_hidden,
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            c"name.name_was_hidden",
            112
        );
    }
}

pub static NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_no_type_available_test_test_info() {
    *NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NameTraitTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NoTypeAvailable".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_type_id_name_trait_test(),
            SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                109,
            ),
            SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNameTraitTestNoTypeAvailableTest>(
                    TestFactoryImpl::<NameTraitTestNoTypeAvailableTest>::new_name_trait_test_no_type_available_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NameTraitTestNoTypeAvailableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NameTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NAME_TRAIT_TEST_NO_TYPE_AVAILABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NameTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NameTraitTestNoTypeAvailableTestVtable {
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
pub struct NameTraitTestParsingPrettyFunctionTest {
    pub base: NameTraitTest,
}

rt::derives!(NameTraitTestParsingPrettyFunctionTest, base: NameTraitTest);

impl NameTraitTestParsingPrettyFunctionTest {
    pub unsafe fn test_body(&self) {
        // Test assumes that __PRETTY_FUNCTION__ and friends return a string
        // containing the type as [T = <type>].
        let name =
            NameTraitBase::get_name_from_type_signature(c"Some signature of a method [T = ClassNameInSignature]".p());
        expect_streq!(
            c"ClassNameInSignature".p(),
            name.value,
            c"\"ClassNameInSignature\"",
            c"name.value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            120
        );
        expect_false!(
            name.name_was_hidden,
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            c"name.name_was_hidden",
            121
        );
        // While object names are generally leaky, the test needs to be cleaned up
        // gracefully.
        if !name.value.is_null() {
            rt::operator_delete_array(name.value.cast::<rt::c_void>());
        }
    }
}

pub static NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_name_trait_test_parsing_pretty_function_test_test_info() {
    *NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NameTraitTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParsingPrettyFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_name_trait_test(), SuiteApiResolver::<NameTraitTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), 115), SuiteApiResolver::<NameTraitTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNameTraitTestParsingPrettyFunctionTest>(TestFactoryImpl::<NameTraitTestParsingPrettyFunctionTest>::new_name_trait_test_parsing_pretty_function_test())).0).release().cast())
    };
}

impl NameTraitTestParsingPrettyFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NameTraitTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NAME_TRAIT_TEST_PARSING_PRETTY_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NameTraitTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NameTraitTestParsingPrettyFunctionTestVtable {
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
pub struct HeapObjectHeaderNameTest {
    pub base: TestWithHeap,
}

rt::derives!(HeapObjectHeaderNameTest, base: TestWithHeap);

impl HeapObjectHeaderNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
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
        type_info: ptr::null(),
        slots: HeapObjectHeaderNameTestVtable {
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
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTestLookupNameThroughGCInfoTest {
    pub base: HeapObjectHeaderNameTest,
}

rt::derives!(HeapObjectHeaderNameTestLookupNameThroughGCInfoTest, base: HeapObjectHeaderNameTest);

impl HeapObjectHeaderNameTestLookupNameThroughGCInfoTest {
    pub unsafe fn test_body(&self) {
        let no_name = make_garbage_collected::<NoName>(self.get_allocation_handle());
        let mut no_name_tuple = HeapObjectHeader::from_object_mut(no_name.cast()).get_name();
        expect_streq!(
            HIDDEN_NAME.p().cast(),
            no_name_tuple.value,
            c"NameProvider::kHiddenName",
            c"no_name_tuple.value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            132
        );
        expect_true!(
            no_name_tuple.name_was_hidden,
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            c"no_name_tuple.name_was_hidden",
            133
        );
        rt::object!(
            class_names_scope = ClassNameAsHeapObjectNameScope::construct(Heap::from_mut(self.get_heap()).cast())
        );
        no_name_tuple = HeapObjectHeader::from_object_mut(no_name.cast()).get_name();
        if NameProvider::supports_cpp_class_names_as_object_names() {
            expect_streq!(
                c"cppgc::internal::(anonymous namespace)::NoName".p(),
                no_name_tuple.value,
                c"\"cppgc::internal::(anonymous namespace)::NoName\"",
                c"no_name_tuple.value",
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                139
            );
            expect_false_2!(
                no_name_tuple.name_was_hidden,
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                c"no_name_tuple.name_was_hidden",
                140
            );
        } else {
            expect_streq!(
                HIDDEN_NAME.p().cast(),
                no_name_tuple.value,
                c"NameProvider::kHiddenName",
                c"no_name_tuple.value",
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                142
            );
            expect_false_2!(
                no_name_tuple.name_was_hidden,
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                c"no_name_tuple.name_was_hidden",
                143
            );
        }
        let other_no_name = make_garbage_collected::<OtherNoName>(self.get_allocation_handle());
        let other_no_name_tuple = HeapObjectHeader::from_object_mut(other_no_name.cast()).get_name();
        if NameProvider::supports_cpp_class_names_as_object_names() {
            expect_streq!(
                c"cppgc::internal::(anonymous namespace)::OtherNoName".p(),
                other_no_name_tuple.value,
                c"\"cppgc::internal::(anonymous namespace)::OtherNoName\"",
                c"other_no_name_tuple.value",
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                152
            );
            expect_false_2!(
                other_no_name_tuple.name_was_hidden,
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                c"other_no_name_tuple.name_was_hidden",
                153
            );
        } else {
            expect_streq!(
                HIDDEN_NAME.p().cast(),
                other_no_name_tuple.value,
                c"NameProvider::kHiddenName",
                c"other_no_name_tuple.value",
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                155
            );
            expect_false_2!(
                other_no_name_tuple.name_was_hidden,
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
                c"other_no_name_tuple.name_was_hidden",
                156
            );
        }
        let class_with_name = make_garbage_collected_4::<ClassWithName, _, _>(
            self.get_allocation_handle(),
            Ptr::new(rt::literal(b"CustomName\0")),
        );
        let class_with_name_tuple = HeapObjectHeader::from_object_mut(class_with_name.cast()).get_name();
        expect_streq!(
            c"CustomName".p(),
            class_with_name_tuple.value,
            c"\"CustomName\"",
            c"class_with_name_tuple.value",
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            163
        );
        expect_false_2!(
            class_with_name_tuple.name_was_hidden,
            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc",
            c"class_with_name_tuple.name_was_hidden",
            164
        );
    }
}

pub static HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_object_header_name_test_lookup_name_through_gc_info_test_test_info() {
    *HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderNameTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupNameThroughGCInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_heap_object_header_name_test(), SuiteApiResolver::<HeapObjectHeaderNameTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), 129), SuiteApiResolver::<HeapObjectHeaderNameTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderNameTestLookupNameThroughGCInfoTest>(TestFactoryImpl::<HeapObjectHeaderNameTestLookupNameThroughGCInfoTest>::new_heap_object_header_name_test_lookup_name_through_gc_info_test())).0).release().cast())
    };
}

impl HeapObjectHeaderNameTestLookupNameThroughGCInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapObjectHeaderNameTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_OBJECT_HEADER_NAME_TEST_LOOKUP_NAME_THROUGH_GC_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapObjectHeaderNameTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapObjectHeaderNameTestLookupNameThroughGCInfoTestVtable {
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
