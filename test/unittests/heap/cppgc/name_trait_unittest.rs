// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/name-trait-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::name_trait::{NameTrait, NameTraitBase, heap_object_name_for_unnamed_object};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_kNoNameDeducible};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_30ff, unique_ptr_45ca, unique_ptr_6b1b, unique_ptr_706a, unique_ptr_710e,
    unique_ptr_84e6,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_ClassWithName_i8_array_ref, MakeGarbageCollected_NoName, MakeGarbageCollected_OtherNoName,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_HeapObjectHeaderNameTest, GetTypeId_NameTraitTest,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoName_vtable {
    pub Trace: unsafe fn(*const NoName, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoName {
    pub vptr: *const rt::Table,
}

pub static NoName_VTABLE: rt::Const<(rt::VTable<NoName_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoName_vtable { Trace: NoName::Trace },
},));

impl NoName {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const NoName_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNoName_vtable {
    pub Trace: unsafe fn(*const OtherNoName, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherNoName {
    pub vptr: *const rt::Table,
}

pub static OtherNoName_VTABLE: rt::Const<(rt::VTable<OtherNoName_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherNoName_vtable { Trace: OtherNoName::Trace },
},));

impl OtherNoName {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OtherNoName_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithName {
    pub base: NameProvider,
    pub name_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithName_vtable {
    pub destroy: unsafe fn(*mut ClassWithName),
    pub delete: unsafe fn(*mut ClassWithName),
    pub GetHumanReadableName: unsafe fn(*const ClassWithName) -> *const i8,
}

pub static ClassWithName_VTABLE: rt::Const<(rt::VTable<ClassWithName_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassWithName_vtable {
        destroy: ClassWithName::dtor,
        delete: |p0| unsafe {
            ClassWithName::dtor(p0);
            GarbageCollected::<ClassWithName>::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: ClassWithName::GetHumanReadableName,
    },
},));

impl ClassWithName {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        let mut this = Self { base: NameProvider::new(), name_: name };
        this.base.vptr = &raw const ClassWithName_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { (*this).name_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_vtable {
    pub destroy: unsafe fn(*mut NameTraitTest),
    pub delete: unsafe fn(*mut NameTraitTest),
    pub SetUp: unsafe fn(*mut NameTraitTest),
    pub TearDown: unsafe fn(*mut NameTraitTest),
    pub TestBody: unsafe fn(*mut NameTraitTest),
    pub Setup: unsafe fn(*mut NameTraitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NameTraitTest_VTABLE: rt::Const<(rt::VTable<NameTraitTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTest_vtable {
        destroy: NameTraitTest::dtor,
        delete: |p0| unsafe {
            NameTraitTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NameTraitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const NameTraitTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_InternalNamesHiddenInOfficialBuild_Test {
    pub base: NameTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_vtable {
    pub destroy: unsafe fn(*mut NameTraitTest_InternalNamesHiddenInOfficialBuild_Test),
    pub delete: unsafe fn(*mut NameTraitTest_InternalNamesHiddenInOfficialBuild_Test),
    pub SetUp: unsafe fn(*mut NameTraitTest_InternalNamesHiddenInOfficialBuild_Test),
    pub TearDown: unsafe fn(*mut NameTraitTest_InternalNamesHiddenInOfficialBuild_Test),
    pub TestBody: unsafe fn(*mut NameTraitTest_InternalNamesHiddenInOfficialBuild_Test),
    pub Setup: unsafe fn(
        *mut NameTraitTest_InternalNamesHiddenInOfficialBuild_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_VTABLE: rt::Const<(
    rt::VTable<NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_vtable {
        destroy: NameTraitTest_InternalNamesHiddenInOfficialBuild_Test::dtor,
        delete: |p0| unsafe {
            NameTraitTest_InternalNamesHiddenInOfficialBuild_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NameTraitTest_InternalNamesHiddenInOfficialBuild_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NameTraitTest_InternalNamesHiddenInOfficialBuild_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NameTraitTest::ctor(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_test_info_() {
    *NameTraitTest_InternalNamesHiddenInOfficialBuild_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_706a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalNamesHiddenInOfficialBuild".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NameTraitTest(),
            SuiteApiResolver::<NameTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<NameTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_706a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NameTraitTest_InternalNamesHiddenInOfficialBuild_Test>>(
                    TestFactoryImpl::<NameTraitTest_InternalNamesHiddenInOfficialBuild_Test>::internal_new_a8b52(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTest_InternalNamesHiddenInOfficialBuild_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameTraitTest::dtor(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_DefaultName_Test {
    pub base: NameTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_DefaultName_Test_vtable {
    pub destroy: unsafe fn(*mut NameTraitTest_DefaultName_Test),
    pub delete: unsafe fn(*mut NameTraitTest_DefaultName_Test),
    pub SetUp: unsafe fn(*mut NameTraitTest_DefaultName_Test),
    pub TearDown: unsafe fn(*mut NameTraitTest_DefaultName_Test),
    pub TestBody: unsafe fn(*mut NameTraitTest_DefaultName_Test),
    pub Setup: unsafe fn(*mut NameTraitTest_DefaultName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NameTraitTest_DefaultName_Test_VTABLE: rt::Const<(rt::VTable<NameTraitTest_DefaultName_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NameTraitTest_DefaultName_Test_vtable {
            destroy: NameTraitTest_DefaultName_Test::dtor,
            delete: |p0| unsafe {
                NameTraitTest_DefaultName_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NameTraitTest_DefaultName_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NameTraitTest_DefaultName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NameTraitTest::ctor(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NameTraitTest_DefaultName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(&raw mut gtest_ar, c"NameProvider::SupportsCppClassNamesAsObjectNames() ? \"cppgc::internal::(anonymous namespace)::NoName\" : \"InternalNode\"".as_ptr(), c"NameTrait<NoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value".as_ptr(), if NameProvider::SupportsCppClassNamesAsObjectNames() { c"cppgc::internal::(anonymous namespace)::NoName".as_ptr() } else { c"InternalNode".as_ptr() }, NameTrait::<NoName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66028(std::ptr::null::<rt::c_void>(), heap_object_name_for_unnamed_object::kUseClassNameIfSupported).value);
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(&raw mut gtest_ar, c"NameProvider::SupportsCppClassNamesAsObjectNames() ? \"cppgc::internal::(anonymous namespace)::OtherNoName\" : \"InternalNode\"".as_ptr(), c"NameTrait<OtherNoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value".as_ptr(), if NameProvider::SupportsCppClassNamesAsObjectNames() { c"cppgc::internal::(anonymous namespace)::OtherNoName".as_ptr() } else { c"InternalNode".as_ptr() }, NameTrait::<OtherNoName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_04dbd(std::ptr::null::<rt::c_void>(), heap_object_name_for_unnamed_object::kUseClassNameIfSupported).value);
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // The following ignores `NameProvider::SupportsCppClassNamesAsObjectNames()`
        // and just always returns the hidden name, independent of the build support.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"InternalNode\"".as_ptr(),
                c"NameTrait<NoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseHiddenName) .value".as_ptr(),
                c"InternalNode".as_ptr(),
                NameTrait::<NoName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66028(
                    std::ptr::null::<rt::c_void>(),
                    heap_object_name_for_unnamed_object::kUseHiddenName,
                )
                .value,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"InternalNode\"".as_ptr(),
                c"NameTrait<OtherNoName>::GetName( nullptr, HeapObjectNameForUnnamedObject::kUseHiddenName) .value"
                    .as_ptr(),
                c"InternalNode".as_ptr(),
                NameTrait::<OtherNoName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_04dbd(
                    std::ptr::null::<rt::c_void>(),
                    heap_object_name_for_unnamed_object::kUseHiddenName,
                )
                .value,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static NameTraitTest_DefaultName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NameTraitTest_DefaultName_Test_test_info_() {
    *NameTraitTest_DefaultName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefaultName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NameTraitTest(),
            SuiteApiResolver::<NameTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<NameTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_45ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NameTraitTest_DefaultName_Test>>(TestFactoryImpl::<
                    NameTraitTest_DefaultName_Test,
                >::internal_new_c34f5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTest_DefaultName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameTraitTest::dtor(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_CustomName_Test {
    pub base: NameTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_CustomName_Test_vtable {
    pub destroy: unsafe fn(*mut NameTraitTest_CustomName_Test),
    pub delete: unsafe fn(*mut NameTraitTest_CustomName_Test),
    pub SetUp: unsafe fn(*mut NameTraitTest_CustomName_Test),
    pub TearDown: unsafe fn(*mut NameTraitTest_CustomName_Test),
    pub TestBody: unsafe fn(*mut NameTraitTest_CustomName_Test),
    pub Setup: unsafe fn(*mut NameTraitTest_CustomName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NameTraitTest_CustomName_Test_VTABLE: rt::Const<(rt::VTable<NameTraitTest_CustomName_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NameTraitTest_CustomName_Test_vtable {
            destroy: NameTraitTest_CustomName_Test::dtor,
            delete: |p0| unsafe {
                NameTraitTest_CustomName_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NameTraitTest_CustomName_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NameTraitTest_CustomName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NameTraitTest::ctor(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NameTraitTest_CustomName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let with_name = MakeGarbageCollected_ClassWithName_i8_array_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            c"CustomName".as_ptr() as *const [i8; 11],
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(&raw mut gtest_ar, c"\"CustomName\"".as_ptr(), c"NameTrait<ClassWithName>::GetName( with_name, HeapObjectNameForUnnamedObject::kUseClassNameIfSupported) .value".as_ptr(), c"CustomName".as_ptr(), NameTrait::<ClassWithName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_cb615(with_name as *const rt::c_void, heap_object_name_for_unnamed_object::kUseClassNameIfSupported).value);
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"CustomName\"".as_ptr(),
                c"NameTrait<ClassWithName>::GetName( with_name, HeapObjectNameForUnnamedObject::kUseHiddenName) .value"
                    .as_ptr(),
                c"CustomName".as_ptr(),
                NameTrait::<ClassWithName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_cb615(
                    with_name as *const rt::c_void,
                    heap_object_name_for_unnamed_object::kUseHiddenName,
                )
                .value,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static NameTraitTest_CustomName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NameTraitTest_CustomName_Test_test_info_() {
    *NameTraitTest_CustomName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b1b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CustomName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NameTraitTest(),
            SuiteApiResolver::<NameTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<NameTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_6b1b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NameTraitTest_CustomName_Test>>(TestFactoryImpl::<
                    NameTraitTest_CustomName_Test,
                >::internal_new_51fe9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTest_CustomName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameTraitTest::dtor(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_NoTypeAvailable_Test {
    pub base: NameTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_NoTypeAvailable_Test_vtable {
    pub destroy: unsafe fn(*mut NameTraitTest_NoTypeAvailable_Test),
    pub delete: unsafe fn(*mut NameTraitTest_NoTypeAvailable_Test),
    pub SetUp: unsafe fn(*mut NameTraitTest_NoTypeAvailable_Test),
    pub TearDown: unsafe fn(*mut NameTraitTest_NoTypeAvailable_Test),
    pub TestBody: unsafe fn(*mut NameTraitTest_NoTypeAvailable_Test),
    pub Setup: unsafe fn(*mut NameTraitTest_NoTypeAvailable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NameTraitTest_NoTypeAvailable_Test_VTABLE: rt::Const<(
    rt::VTable<NameTraitTest_NoTypeAvailable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTest_NoTypeAvailable_Test_vtable {
        destroy: NameTraitTest_NoTypeAvailable_Test::dtor,
        delete: |p0| unsafe {
            NameTraitTest_NoTypeAvailable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NameTraitTest_NoTypeAvailable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NameTraitTest_NoTypeAvailable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NameTraitTest::ctor(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NameTraitTest_NoTypeAvailable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let name = NameTraitBase::GetNameFromTypeSignature(std::ptr::null::<i8>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"NameProvider::kNoNameDeducible".as_ptr(),
                c"name.value".as_ptr(),
                NameProvider_kNoNameDeducible.p() as *const i8,
                name.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(name.name_was_hidden),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"name.name_was_hidden".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static NameTraitTest_NoTypeAvailable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NameTraitTest_NoTypeAvailable_Test_test_info_() {
    *NameTraitTest_NoTypeAvailable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84e6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoTypeAvailable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NameTraitTest(),
            SuiteApiResolver::<NameTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<NameTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_84e6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NameTraitTest_NoTypeAvailable_Test>>(TestFactoryImpl::<
                    NameTraitTest_NoTypeAvailable_Test,
                >::internal_new_157b0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NameTraitTest_NoTypeAvailable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameTraitTest::dtor(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_ParsingPrettyFunction_Test {
    pub base: NameTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitTest_ParsingPrettyFunction_Test_vtable {
    pub destroy: unsafe fn(*mut NameTraitTest_ParsingPrettyFunction_Test),
    pub delete: unsafe fn(*mut NameTraitTest_ParsingPrettyFunction_Test),
    pub SetUp: unsafe fn(*mut NameTraitTest_ParsingPrettyFunction_Test),
    pub TearDown: unsafe fn(*mut NameTraitTest_ParsingPrettyFunction_Test),
    pub TestBody: unsafe fn(*mut NameTraitTest_ParsingPrettyFunction_Test),
    pub Setup: unsafe fn(*mut NameTraitTest_ParsingPrettyFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NameTraitTest_ParsingPrettyFunction_Test_VTABLE: rt::Const<(
    rt::VTable<NameTraitTest_ParsingPrettyFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NameTraitTest_ParsingPrettyFunction_Test_vtable {
        destroy: NameTraitTest_ParsingPrettyFunction_Test::dtor,
        delete: |p0| unsafe {
            NameTraitTest_ParsingPrettyFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NameTraitTest_ParsingPrettyFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NameTraitTest_ParsingPrettyFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NameTraitTest::ctor(this as *mut NameTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const NameTraitTest_ParsingPrettyFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test assumes that __PRETTY_FUNCTION__ and friends return a string
        // containing the type as [T = <type>].
        let name =
            NameTraitBase::GetNameFromTypeSignature(c"Some signature of a method [T = ClassNameInSignature]".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"ClassNameInSignature\"".as_ptr(),
                c"name.value".as_ptr(),
                c"ClassNameInSignature".as_ptr(),
                name.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(name.name_was_hidden),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"name.name_was_hidden".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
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

pub static NameTraitTest_ParsingPrettyFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NameTraitTest_ParsingPrettyFunction_Test_test_info_() {
    *NameTraitTest_ParsingPrettyFunction_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_30ff);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NameTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ParsingPrettyFunction".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_NameTraitTest(),
                SuiteApiResolver::<NameTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                    115,
                ),
                SuiteApiResolver::<NameTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                    115,
                ),
                unique_ptr_30ff::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NameTraitTest_ParsingPrettyFunction_Test>>(
                        TestFactoryImpl::<NameTraitTest_ParsingPrettyFunction_Test>::internal_new_f0e5c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NameTraitTest_ParsingPrettyFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameTraitTest::dtor(this as *mut NameTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTest_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderNameTest),
    pub Setup: unsafe fn(*mut HeapObjectHeaderNameTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderNameTest_VTABLE: rt::Const<(rt::VTable<HeapObjectHeaderNameTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectHeaderNameTest_vtable {
            destroy: HeapObjectHeaderNameTest::dtor,
            delete: |p0| unsafe {
                HeapObjectHeaderNameTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapObjectHeaderNameTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const HeapObjectHeaderNameTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test {
    pub base: HeapObjectHeaderNameTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test),
    pub Setup: unsafe fn(
        *mut HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_vtable {
        destroy: HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapObjectHeaderNameTest::ctor(this as *mut HeapObjectHeaderNameTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let no_name = MakeGarbageCollected_NoName(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let mut no_name_tuple =
            HeapObjectHeader::GetName(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(no_name as *mut rt::c_void));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"NameProvider::kHiddenName".as_ptr(),
                c"no_name_tuple.value".as_ptr(),
                NameProvider_kHiddenName.p() as *const i8,
                no_name_tuple.value,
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
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(no_name_tuple.name_was_hidden),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"no_name_tuple.name_was_hidden".as_ptr(),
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
        rt::local!(class_names_scope, ClassNameAsHeapObjectNameScope);
        ClassNameAsHeapObjectNameScope::ctor(
            class_names_scope,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
        );
        let _class_names_scope = rt::guard(class_names_scope);
        no_name_tuple =
            HeapObjectHeader::GetName(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(no_name as *mut rt::c_void));
        if NameProvider::SupportsCppClassNamesAsObjectNames() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"cppgc::internal::(anonymous namespace)::NoName\"".as_ptr(),
                    c"no_name_tuple.value".as_ptr(),
                    c"cppgc::internal::(anonymous namespace)::NoName".as_ptr(),
                    no_name_tuple.value,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            139,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(no_name_tuple.name_was_hidden),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            140,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"NameProvider::kHiddenName".as_ptr(),
                    c"no_name_tuple.value".as_ptr(),
                    NameProvider_kHiddenName.p() as *const i8,
                    no_name_tuple.value,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            142,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(no_name_tuple.name_was_hidden),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_21, basic_string<i8>);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            143,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_21.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_21.live()
                            }),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
        }
        let other_no_name =
            MakeGarbageCollected_OtherNoName(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        let other_no_name_tuple = HeapObjectHeader::GetName(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            other_no_name as *mut rt::c_void,
        ));
        if NameProvider::SupportsCppClassNamesAsObjectNames() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"cppgc::internal::(anonymous namespace)::OtherNoName\"".as_ptr(),
                    c"other_no_name_tuple.value".as_ptr(),
                    c"cppgc::internal::(anonymous namespace)::OtherNoName".as_ptr(),
                    other_no_name_tuple.value,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(other_no_name_tuple.name_was_hidden),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            153,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"other_no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"NameProvider::kHiddenName".as_ptr(),
                    c"other_no_name_tuple.value".as_ptr(),
                    NameProvider_kHiddenName.p() as *const i8,
                    other_no_name_tuple.value,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(other_no_name_tuple.name_was_hidden),
                    expected_result: false,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_35, basic_string<i8>);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                                __size_: 54,
                                _of: std::marker::PhantomData,
                            },
                            156,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_35.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"other_no_name_tuple.name_was_hidden".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_35.live()
                            }),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
        }
        let class_with_name = MakeGarbageCollected_ClassWithName_i8_array_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            c"CustomName".as_ptr() as *const [i8; 11],
        );
        let class_with_name_tuple = HeapObjectHeader::GetName(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
            class_with_name as *mut rt::c_void,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"CustomName\"".as_ptr(),
                c"class_with_name_tuple.value".as_ptr(),
                c"CustomName".as_ptr(),
                class_with_name_tuple.value,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(class_with_name_tuple.name_was_hidden),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"class_with_name_tuple.name_was_hidden".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
    }
}

pub static HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_test_info_() {
    *HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_710e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderNameTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupNameThroughGCInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapObjectHeaderNameTest(),
            SuiteApiResolver::<HeapObjectHeaderNameTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<HeapObjectHeaderNameTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/name-trait-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_710e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test>>(
                    TestFactoryImpl::<HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test>::internal_new_5ea57(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderNameTest_LookupNameThroughGCInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapObjectHeaderNameTest::dtor(this as *mut HeapObjectHeaderNameTest); }
}
