// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/managed-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_internal::{ManagedTypeId, WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG};
use crate::include::v8_isolate::CreateParams;
use crate::lib::memory::{
    UniquePtrDeleteCounter, UniquePtrManagedTestCollectAcrossIsolatesTest,
    UniquePtrManagedTestCppGCManagedGCCausesDestructionTest, UniquePtrManagedTestDisposeAcrossIsolatesTest,
    UniquePtrManagedTestDisposeCausesDestruction1Test, UniquePtrManagedTestDisposeCausesDestruction2Test,
    UniquePtrManagedTestDisposeWithAnotherSharedPtrTest, UniquePtrManagedTestGCCausesDestructionTest,
    UniquePtrManagedTestTrustedManagedTest, UniquePtrTestWithZoneDisposeAcrossIsolatesSharedTest, allocator,
    make_shared, make_unique, shared_ptr,
};
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check_eq, cmp_eq_impl_ptr_2, v8_fatal};
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::cmp_eq_impl_isize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::managed::{CppGCManaged, Managed, ManagedPtr, ManagedPtrDestructor, TrustedManaged};
use crate::src::utils::allocation::Malloced;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_with_internal_isolate_mixin, get_type_id_test_with_zone,
};
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, SuiteApiResolverTestWithZone, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteCounter {
    pub deleted: *mut i32,
}

impl DeleteCounter {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::TestDeleteCounter;

    #[inline]
    pub unsafe fn new(deleted: *mut i32) -> Self {
        let this = Self { deleted };
        *this.deleted = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).deleted = (*(*this).deleted).wrapping_add(1); }

    #[inline]
    pub unsafe fn deleter(arg: *mut rt::c_void) {
        if !(arg as *mut Self).is_null() {
            Self::destroy(arg as *mut Self);
            rt::operator_delete(arg);
        }
    }
}

impl New<*mut i32, false, (), (), (), false> for DeleteCounter {
    #[inline(always)]
    unsafe fn new(deleted: *mut i32) -> Self { DeleteCounter::new(deleted) }
}

impl Destroy<(), (), (), 0, 0, 0> for DeleteCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DeleteCounter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSharedManagedTag {
    pub dummy: i32,
}

impl WithSharedManagedTag {
    #[inline]
    pub unsafe fn new(dummy: i32) -> Self { Self { dummy } }

    #[inline]
    pub unsafe fn dummy(this: *mut Self) -> i32 { (*this).dummy }
}

impl New<i32, false, (), (), (), false> for WithSharedManagedTag {
    #[inline(always)]
    unsafe fn new(dummy: i32) -> Self { WithSharedManagedTag::new(dummy) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestGCCausesDestructionTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestGCCausesDestructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut deleted1: i32 = 0;
        let mut deleted2: i32 = 0;
        rt::scoped!(UniquePtrDeleteCounter, d2 = make_unique::<DeleteCounter>(DeleteCounter::new(&raw mut deleted2)));
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )));
            use_2!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                0,
                make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted1),
                AllocationType::Young
            )));
        }
        // We need to invoke GC without stack, otherwise the objects may survive.
        rt::object!(
            scope =
                DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))
        );
        invoke_memory_reducing_major_gcs(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        check_eq!(1, deleted1, c"1 == deleted1");
        check_eq!(0, deleted2, c"0 == deleted2");
        UniquePtrDeleteCounter::reset::<()>(&raw mut d2, std::ptr::null_mut::<DeleteCounter>());
        check_eq!(1, deleted2, c"1 == deleted2");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestGCCausesDestructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GCCausesDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrManagedTestGCCausesDestructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestGCCausesDestructionTest>>(TestFactoryImplVtable::<ManagedTestGCCausesDestructionTest>::new_managed_test_gc_causes_destruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestGCCausesDestructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_GC_CAUSES_DESTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestGCCausesDestructionTestVtable {
    pub destroy: unsafe fn(*mut ManagedTestGCCausesDestructionTest),
    pub delete: unsafe fn(*mut ManagedTestGCCausesDestructionTest),
    pub set_up: unsafe fn(*mut ManagedTestGCCausesDestructionTest),
    pub tear_down: unsafe fn(*mut ManagedTestGCCausesDestructionTest),
    pub test_body: unsafe fn(*mut ManagedTestGCCausesDestructionTest),
    pub setup: unsafe fn(*mut ManagedTestGCCausesDestructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_GC_CAUSES_DESTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestGCCausesDestructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestGCCausesDestructionTestVtable {
        destroy: ManagedTestGCCausesDestructionTest::destroy,
        delete: |p0| unsafe {
            ManagedTestGCCausesDestructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestGCCausesDestructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestCppGCManagedGCCausesDestructionTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestCppGCManagedGCCausesDestructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut deleted: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )));
            use_2!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                0,
                make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted),
                AllocationType::Young
            )));
        }
        rt::object!(
            scope =
                DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))
        );
        invoke_memory_reducing_major_gcs(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_managed_test_cpp_gc_managed_gc_causes_destruction_test_test_info() {
    *MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestCppGCManagedGCCausesDestructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CppGCManagedGCCausesDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrManagedTestCppGCManagedGCCausesDestructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestCppGCManagedGCCausesDestructionTest>>(TestFactoryImplVtable::<ManagedTestCppGCManagedGCCausesDestructionTest>::new_managed_test_cpp_gc_managed_gc_causes_destruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestCppGCManagedGCCausesDestructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestCppGCManagedGCCausesDestructionTestVtable {
    pub destroy: unsafe fn(*mut ManagedTestCppGCManagedGCCausesDestructionTest),
    pub delete: unsafe fn(*mut ManagedTestCppGCManagedGCCausesDestructionTest),
    pub set_up: unsafe fn(*mut ManagedTestCppGCManagedGCCausesDestructionTest),
    pub tear_down: unsafe fn(*mut ManagedTestCppGCManagedGCCausesDestructionTest),
    pub test_body: unsafe fn(*mut ManagedTestCppGCManagedGCCausesDestructionTest),
    pub setup: unsafe fn(*mut ManagedTestCppGCManagedGCCausesDestructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestCppGCManagedGCCausesDestructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestCppGCManagedGCCausesDestructionTestVtable {
        destroy: ManagedTestCppGCManagedGCCausesDestructionTest::destroy,
        delete: |p0| unsafe {
            ManagedTestCppGCManagedGCCausesDestructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestCppGCManagedGCCausesDestructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeCausesDestruction1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestDisposeCausesDestruction1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = Isolate::array_buffer_allocator(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let isolate = v8_isolate::Isolate::make(create_params);
        let i_isolate = isolate as *mut Isolate;
        v8_isolate::Isolate::enter(isolate);
        let mut deleted1: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            use_2!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate,
                0,
                make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted1),
                AllocationType::Young
            )));
        }
        v8_isolate::Isolate::exit(isolate);
        v8_isolate::Isolate::dispose(isolate);
        check_eq!(1, deleted1, c"1 == deleted1");
    }
}

pub static MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_causes_destruction1_test_test_info() {
    *MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestDisposeCausesDestruction1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DisposeCausesDestruction1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrManagedTestDisposeCausesDestruction1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestDisposeCausesDestruction1Test>>(TestFactoryImplVtable::<ManagedTestDisposeCausesDestruction1Test>::new_managed_test_dispose_causes_destruction1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestDisposeCausesDestruction1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeCausesDestruction1TestVtable {
    pub destroy: unsafe fn(*mut ManagedTestDisposeCausesDestruction1Test),
    pub delete: unsafe fn(*mut ManagedTestDisposeCausesDestruction1Test),
    pub set_up: unsafe fn(*mut ManagedTestDisposeCausesDestruction1Test),
    pub tear_down: unsafe fn(*mut ManagedTestDisposeCausesDestruction1Test),
    pub test_body: unsafe fn(*mut ManagedTestDisposeCausesDestruction1Test),
    pub setup: unsafe fn(*mut ManagedTestDisposeCausesDestruction1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestDisposeCausesDestruction1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestDisposeCausesDestruction1TestVtable {
        destroy: ManagedTestDisposeCausesDestruction1Test::destroy,
        delete: |p0| unsafe {
            ManagedTestDisposeCausesDestruction1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestDisposeCausesDestruction1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeCausesDestruction2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestDisposeCausesDestruction2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = Isolate::array_buffer_allocator(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let isolate = v8_isolate::Isolate::make(create_params);
        let i_isolate = isolate as *mut Isolate;
        v8_isolate::Isolate::enter(isolate);
        let mut deleted1: i32 = 0;
        let mut deleted2: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            use_2!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate,
                0,
                make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted1),
                AllocationType::Young
            )));
        }
        let d2 = rt::new_at(
            rt::operator_new(size_of::<DeleteCounter>()) as *mut DeleteCounter,
            DeleteCounter::new(&raw mut deleted2),
        );
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                0,
                d2 as *mut rt::c_void,
                Some(DeleteCounter::deleter),
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
        );
        Isolate::register_managed_ptr_destructor(i_isolate, destructor);
        v8_isolate::Isolate::exit(isolate);
        v8_isolate::Isolate::dispose(isolate);
        check_eq!(1, deleted1, c"1 == deleted1");
        check_eq!(1, deleted2, c"1 == deleted2");
    }
}

pub static MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_causes_destruction2_test_test_info() {
    *MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestDisposeCausesDestruction2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DisposeCausesDestruction2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                96,
            ),
            UniquePtrManagedTestDisposeCausesDestruction2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestDisposeCausesDestruction2Test>>(TestFactoryImplVtable::<ManagedTestDisposeCausesDestruction2Test>::new_managed_test_dispose_causes_destruction2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestDisposeCausesDestruction2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeCausesDestruction2TestVtable {
    pub destroy: unsafe fn(*mut ManagedTestDisposeCausesDestruction2Test),
    pub delete: unsafe fn(*mut ManagedTestDisposeCausesDestruction2Test),
    pub set_up: unsafe fn(*mut ManagedTestDisposeCausesDestruction2Test),
    pub tear_down: unsafe fn(*mut ManagedTestDisposeCausesDestruction2Test),
    pub test_body: unsafe fn(*mut ManagedTestDisposeCausesDestruction2Test),
    pub setup: unsafe fn(*mut ManagedTestDisposeCausesDestruction2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestDisposeCausesDestruction2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestDisposeCausesDestruction2TestVtable {
        destroy: ManagedTestDisposeCausesDestruction2Test::destroy,
        delete: |p0| unsafe {
            ManagedTestDisposeCausesDestruction2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestDisposeCausesDestruction2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeWithAnotherSharedPtrTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestDisposeWithAnotherSharedPtrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = Isolate::array_buffer_allocator(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let isolate = v8_isolate::Isolate::make(create_params);
        let i_isolate = isolate as *mut Isolate;
        v8_isolate::Isolate::enter(isolate);
        let mut deleted1: i32 = 0;
        {
            rt::scoped!(
                shared_ptr<DeleteCounter>,
                shared = make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted1)
            );
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                use_2!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                    i_isolate,
                    0,
                    <shared_ptr<DeleteCounter>>::new_copy(shared),
                    AllocationType::Young
                )));
            }
            v8_isolate::Isolate::exit(isolate);
            v8_isolate::Isolate::dispose(isolate);
            check_eq!(0, deleted1, c"0 == deleted1");
        }
        // Should be deleted after the second shared pointer is destroyed.
        check_eq!(1, deleted1, c"1 == deleted1");
    }
}

pub static MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_with_another_shared_ptr_test_test_info() {
    *MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestDisposeWithAnotherSharedPtrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DisposeWithAnotherSharedPtr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrManagedTestDisposeWithAnotherSharedPtrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestDisposeWithAnotherSharedPtrTest>>(TestFactoryImplVtable::<ManagedTestDisposeWithAnotherSharedPtrTest>::new_managed_test_dispose_with_another_shared_ptr_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestDisposeWithAnotherSharedPtrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeWithAnotherSharedPtrTestVtable {
    pub destroy: unsafe fn(*mut ManagedTestDisposeWithAnotherSharedPtrTest),
    pub delete: unsafe fn(*mut ManagedTestDisposeWithAnotherSharedPtrTest),
    pub set_up: unsafe fn(*mut ManagedTestDisposeWithAnotherSharedPtrTest),
    pub tear_down: unsafe fn(*mut ManagedTestDisposeWithAnotherSharedPtrTest),
    pub test_body: unsafe fn(*mut ManagedTestDisposeWithAnotherSharedPtrTest),
    pub setup: unsafe fn(*mut ManagedTestDisposeWithAnotherSharedPtrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestDisposeWithAnotherSharedPtrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestDisposeWithAnotherSharedPtrTestVtable {
        destroy: ManagedTestDisposeWithAnotherSharedPtrTest::destroy,
        delete: |p0| unsafe {
            ManagedTestDisposeWithAnotherSharedPtrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestDisposeWithAnotherSharedPtrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithZoneDisposeAcrossIsolatesSharedTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl TestWithZoneDisposeAcrossIsolatesSharedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(shared_heap_flag_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_heap, true));
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
        let isolate1 = v8_isolate::Isolate::make(create_params);
        let i_isolate1 = isolate1 as *mut Isolate;
        v8_isolate::Isolate::enter(isolate1);
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            let isolate2 = v8_isolate::Isolate::make(create_params);
            let i_isolate2 = isolate2 as *mut Isolate;
            v8_isolate::Isolate::enter(isolate2);
            let managed1: DirectHandle<Managed<WithSharedManagedTag>> = {
                let _scope2 = rt::scoped(HandleScope::new(i_isolate2));
                rt::scoped!(
                    shared_ptr<WithSharedManagedTag>,
                    shared = make_shared::<i32, WithSharedManagedTag, i32>(42)
                );
                let managed2 = Managed::<WithSharedManagedTag>::from(
                    i_isolate2,
                    size_of::<WithSharedManagedTag>(),
                    <shared_ptr<WithSharedManagedTag>>::new_copy(shared),
                    AllocationType::SharedOld,
                );
                check_eq!(
                    WithSharedManagedTag::dummy(ManagedPtr::<WithSharedManagedTag>::arrow(
                        &mut rt::scoped(Managed::<WithSharedManagedTag>::ptr::<
                            { WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG },
                        >(managed2.arrow().arrow().arrow()))
                        .0
                    )),
                    42,
                    c"managed2->ptr()->dummy() == 42"
                );
                v8_isolate::Isolate::exit(isolate2);
                check_eq!(
                    WithSharedManagedTag::dummy(ManagedPtr::<WithSharedManagedTag>::arrow(
                        &mut rt::scoped(Managed::<WithSharedManagedTag>::ptr::<
                            { WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG },
                        >(managed2.arrow().arrow().arrow()))
                        .0
                    )),
                    42,
                    c"managed2->ptr()->dummy() == 42"
                );
                DirectHandle::<Managed<WithSharedManagedTag>>::with_object(managed2.deref(), i_isolate1)
            };
            v8_isolate::Isolate::dispose(isolate2);
            check_eq!(
                WithSharedManagedTag::dummy(ManagedPtr::<WithSharedManagedTag>::arrow(
                    &mut rt::scoped(
                        Managed::<WithSharedManagedTag>::ptr::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(
                            managed1.arrow().arrow().arrow()
                        )
                    )
                    .0
                )),
                42,
                c"managed1->ptr()->dummy() == 42"
            );
        }
        v8_isolate::Isolate::exit(isolate1);
        v8_isolate::Isolate::dispose(isolate1);
        if !(*create_params).array_buffer_allocator.is_null() {
            ((**((*create_params).array_buffer_allocator as *const *const ArrayBufferAllocatorVtable)).delete)(
                (*create_params).array_buffer_allocator,
            );
        }
    }
}

pub static TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_with_zone_dispose_across_isolates_shared_test_test_info() {
    *TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTestWithZoneDisposeAcrossIsolatesSharedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TestWithZone".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DisposeAcrossIsolatesShared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrTestWithZoneDisposeAcrossIsolatesSharedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TestWithZoneDisposeAcrossIsolatesSharedTest>>(TestFactoryImplVtable::<TestWithZoneDisposeAcrossIsolatesSharedTest>::new_test_with_zone_dispose_across_isolates_shared_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithZoneDisposeAcrossIsolatesSharedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithZoneDisposeAcrossIsolatesSharedTestVtable {
    pub destroy: unsafe fn(*mut TestWithZoneDisposeAcrossIsolatesSharedTest),
    pub delete: unsafe fn(*mut TestWithZoneDisposeAcrossIsolatesSharedTest),
    pub set_up: unsafe fn(*mut TestWithZoneDisposeAcrossIsolatesSharedTest),
    pub tear_down: unsafe fn(*mut TestWithZoneDisposeAcrossIsolatesSharedTest),
    pub test_body: unsafe fn(*mut TestWithZoneDisposeAcrossIsolatesSharedTest),
    pub setup: unsafe fn(*mut TestWithZoneDisposeAcrossIsolatesSharedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithZoneDisposeAcrossIsolatesSharedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithZoneDisposeAcrossIsolatesSharedTestVtable {
        destroy: TestWithZoneDisposeAcrossIsolatesSharedTest::destroy,
        delete: |p0| unsafe {
            TestWithZoneDisposeAcrossIsolatesSharedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithZoneDisposeAcrossIsolatesSharedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeAcrossIsolatesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestDisposeAcrossIsolatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = Isolate::array_buffer_allocator(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let mut deleted: i32 = 0;
        let isolate1 = v8_isolate::Isolate::make(create_params);
        let i_isolate1 = isolate1 as *mut Isolate;
        v8_isolate::Isolate::enter(isolate1);
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            rt::scoped!(
                shared_ptr<DeleteCounter>,
                shared = make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted)
            );
            use_!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate1,
                0,
                <shared_ptr<DeleteCounter>>::new_copy(shared),
                AllocationType::Young
            )));
            let isolate2 = v8_isolate::Isolate::make(create_params);
            let i_isolate2 = isolate2 as *mut Isolate;
            v8_isolate::Isolate::enter(isolate2);
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate2));
                use_!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                    i_isolate2,
                    0,
                    <shared_ptr<DeleteCounter>>::new_copy(shared),
                    AllocationType::Young
                )));
                <shared_ptr<DeleteCounter>>::reset(&raw mut shared);
            }
            v8_isolate::Isolate::exit(isolate2);
            v8_isolate::Isolate::dispose(isolate2);
            // The DeleteCounter is kept alive by the CppGCManaged in the first isolate.
            check_eq!(0, deleted, c"0 == deleted");
        }
        // Should be deleted after the first isolate is destroyed.
        v8_isolate::Isolate::exit(isolate1);
        v8_isolate::Isolate::dispose(isolate1);
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_across_isolates_test_test_info() {
    *MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestDisposeAcrossIsolatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DisposeAcrossIsolates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                186,
            ),
            UniquePtrManagedTestDisposeAcrossIsolatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestDisposeAcrossIsolatesTest>>(TestFactoryImplVtable::<ManagedTestDisposeAcrossIsolatesTest>::new_managed_test_dispose_across_isolates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestDisposeAcrossIsolatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestDisposeAcrossIsolatesTestVtable {
    pub destroy: unsafe fn(*mut ManagedTestDisposeAcrossIsolatesTest),
    pub delete: unsafe fn(*mut ManagedTestDisposeAcrossIsolatesTest),
    pub set_up: unsafe fn(*mut ManagedTestDisposeAcrossIsolatesTest),
    pub tear_down: unsafe fn(*mut ManagedTestDisposeAcrossIsolatesTest),
    pub test_body: unsafe fn(*mut ManagedTestDisposeAcrossIsolatesTest),
    pub setup: unsafe fn(*mut ManagedTestDisposeAcrossIsolatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestDisposeAcrossIsolatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestDisposeAcrossIsolatesTestVtable {
        destroy: ManagedTestDisposeAcrossIsolatesTest::destroy,
        delete: |p0| unsafe {
            ManagedTestDisposeAcrossIsolatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestDisposeAcrossIsolatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestCollectAcrossIsolatesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestCollectAcrossIsolatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = Isolate::array_buffer_allocator(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let mut deleted: i32 = 0;
        let isolate1 = v8_isolate::Isolate::make(create_params);
        let i_isolate1 = isolate1 as *mut Isolate;
        v8_isolate::Isolate::enter(isolate1);
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            rt::scoped!(
                shared_ptr<DeleteCounter>,
                shared = make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted)
            );
            use_!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate1,
                0,
                <shared_ptr<DeleteCounter>>::new_copy(shared),
                AllocationType::Young
            )));
            let isolate2 = v8_isolate::Isolate::make(create_params);
            let i_isolate2 = isolate2 as *mut Isolate;
            v8_isolate::Isolate::enter(isolate2);
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate2));
                use_!(Use::new::<Handle<CppGCManaged<DeleteCounter>>>(&mut CppGCManaged::<DeleteCounter>::create(
                    i_isolate2,
                    0,
                    <shared_ptr<DeleteCounter>>::new_copy(shared),
                    AllocationType::Young
                )));
                <shared_ptr<DeleteCounter>>::reset(&raw mut shared);
            }
            invoke_memory_reducing_major_gcs(i_isolate2);
            check_eq!(0, deleted, c"0 == deleted");
            v8_isolate::Isolate::exit(isolate2);
            v8_isolate::Isolate::dispose(isolate2);
            check_eq!(0, deleted, c"0 == deleted");
        }
        // Should be deleted after the first isolate is destroyed.
        // We need to invoke GC without stack, otherwise the object may survive.
        {
            rt::object!(scope = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(i_isolate1)));
            invoke_memory_reducing_major_gcs(i_isolate1);
        }
        check_eq!(1, deleted, c"1 == deleted");
        v8_isolate::Isolate::exit(isolate1);
        v8_isolate::Isolate::dispose(isolate1);
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_managed_test_collect_across_isolates_test_test_info() {
    *MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestCollectAcrossIsolatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CollectAcrossIsolates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrManagedTestCollectAcrossIsolatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestCollectAcrossIsolatesTest>>(TestFactoryImplVtable::<ManagedTestCollectAcrossIsolatesTest>::new_managed_test_collect_across_isolates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestCollectAcrossIsolatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestCollectAcrossIsolatesTestVtable {
    pub destroy: unsafe fn(*mut ManagedTestCollectAcrossIsolatesTest),
    pub delete: unsafe fn(*mut ManagedTestCollectAcrossIsolatesTest),
    pub set_up: unsafe fn(*mut ManagedTestCollectAcrossIsolatesTest),
    pub tear_down: unsafe fn(*mut ManagedTestCollectAcrossIsolatesTest),
    pub test_body: unsafe fn(*mut ManagedTestCollectAcrossIsolatesTest),
    pub setup: unsafe fn(*mut ManagedTestCollectAcrossIsolatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_VTABLE: rt::Const<(
    rt::VTable<ManagedTestCollectAcrossIsolatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTestCollectAcrossIsolatesTestVtable {
        destroy: ManagedTestCollectAcrossIsolatesTest::destroy,
        delete: |p0| unsafe {
            ManagedTestCollectAcrossIsolatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ManagedTestCollectAcrossIsolatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestTrustedManagedTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ManagedTestTrustedManagedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut deleted: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )));
            rt::scoped!(
                shared_ptr<DeleteCounter>,
                shared = make_shared::<*mut i32, DeleteCounter, *mut i32>(&raw mut deleted)
            );
            let expected = shared.get();
            let _cmp = cmp_eq_impl_isize_i32(1, shared.use_count());
            rt::check!(_cmp, v8_fatal, c"1 == shared.use_count()");
            let trusted_managed = TrustedManaged::<DeleteCounter>::from(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                0,
                <shared_ptr<DeleteCounter>>::new_copy(shared),
            );
            let _cmp = cmp_eq_impl_isize_i32(2, shared.use_count());
            rt::check!(_cmp, v8_fatal, c"2 == shared.use_count()");
            let _cmp = cmp_eq_impl_ptr_2::<DeleteCounter>(
                expected,
                TrustedManaged::<DeleteCounter>::raw(
                    trusted_managed.arrow().arrow().arrow(),
                    PerThreadAssertScopeEmpty::<false>::new(),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == trusted_managed->raw(DisallowGarbageCollection{})");
            let _cmp = cmp_eq_impl_ptr_2::<DeleteCounter>(
                expected,
                TrustedManaged::<DeleteCounter>::unsafe_raw(trusted_managed.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"expected == trusted_managed->unsafe_raw()");
            let _cmp = cmp_eq_impl_isize_i32(2, shared.use_count());
            rt::check!(_cmp, v8_fatal, c"2 == shared.use_count()");
            {
                rt::scoped!(
                    shared_ptr<DeleteCounter>,
                    copy = TrustedManaged::<DeleteCounter>::get(trusted_managed.arrow().arrow().arrow())
                );
                let _cmp = cmp_eq_impl_ptr_2::<DeleteCounter>(expected, copy.get());
                rt::check!(_cmp, v8_fatal, c"expected == copy.get()");
                let _cmp = cmp_eq_impl_isize_i32(3, shared.use_count());
                rt::check!(_cmp, v8_fatal, c"3 == shared.use_count()");
            }
            let _cmp = cmp_eq_impl_isize_i32(2, shared.use_count());
            rt::check!(_cmp, v8_fatal, c"2 == shared.use_count()");
            <shared_ptr<DeleteCounter>>::reset(&raw mut shared);
            check_eq!(0, deleted, c"0 == deleted");
            invoke_memory_reducing_major_gcs(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ));
            check_eq!(0, deleted, c"0 == deleted");
            let _cmp = cmp_eq_impl_ptr_2::<DeleteCounter>(
                expected,
                TrustedManaged::<DeleteCounter>::raw(
                    trusted_managed.arrow().arrow().arrow(),
                    PerThreadAssertScopeEmpty::<false>::new(),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == trusted_managed->raw(DisallowGarbageCollection{})");
            let _cmp = cmp_eq_impl_ptr_2::<DeleteCounter>(
                expected,
                TrustedManaged::<DeleteCounter>::unsafe_raw(trusted_managed.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"expected == trusted_managed->unsafe_raw()");
        }
        rt::object!(
            scope =
                DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))
        );
        invoke_memory_reducing_major_gcs(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_TRUSTED_MANAGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_managed_test_trusted_managed_test_test_info() {
    *MANAGED_TEST_TRUSTED_MANAGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrManagedTestTrustedManagedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrustedManaged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                259,
            ),
            UniquePtrManagedTestTrustedManagedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ManagedTestTrustedManagedTest>>(
                    TestFactoryImplVtable::<ManagedTestTrustedManagedTest>::new_managed_test_trusted_managed_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTestTrustedManagedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const MANAGED_TEST_TRUSTED_MANAGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestTrustedManagedTestVtable {
    pub destroy: unsafe fn(*mut ManagedTestTrustedManagedTest),
    pub delete: unsafe fn(*mut ManagedTestTrustedManagedTest),
    pub set_up: unsafe fn(*mut ManagedTestTrustedManagedTest),
    pub tear_down: unsafe fn(*mut ManagedTestTrustedManagedTest),
    pub test_body: unsafe fn(*mut ManagedTestTrustedManagedTest),
    pub setup: unsafe fn(*mut ManagedTestTrustedManagedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MANAGED_TEST_TRUSTED_MANAGED_TEST_VTABLE: rt::Const<(rt::VTable<ManagedTestTrustedManagedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedTestTrustedManagedTestVtable {
            destroy: ManagedTestTrustedManagedTest::destroy,
            delete: |p0| unsafe {
                ManagedTestTrustedManagedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ManagedTestTrustedManagedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
