// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/managed-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::{
    UniquePtrManagedTestCollectAcrossIsolatesTest, UniquePtrManagedTestCppGCManagedGCCausesDestructionTest,
    UniquePtrManagedTestDisposeAcrossIsolatesTest, UniquePtrManagedTestDisposeCausesDestruction1Test,
    UniquePtrManagedTestDisposeCausesDestruction2Test, UniquePtrManagedTestDisposeWithAnotherSharedPtrTest,
    UniquePtrManagedTestGCCausesDestructionTest, UniquePtrManagedTestTrustedManagedTest,
    UniquePtrTestWithZoneDisposeAcrossIsolatesSharedTest, allocator, default_delete, make_shared_with_arg, make_unique,
    shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::base::macros::{Use, use_, use_2};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandleWithSharedManagedTag, HandleScope};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::managed::{CppGCManaged, Managed, ManagedPtrDestructor, TrustedManaged};
use crate::src::utils::allocation::Malloced;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_with_internal_isolate_mixin, get_type_id_test_with_zone,
};
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteCounter {
    pub deleted: Ptr<i32>,
}

impl DeleteCounter {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::TestDeleteCounter;

    #[inline]
    pub unsafe fn new(deleted: Ptr<i32>) -> Self {
        let this = Self { deleted };
        *this.deleted.m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.deleted.m() = (*self.deleted).wrapping_add(1); }

    #[inline]
    pub unsafe fn deleter(arg: Ptr<rt::c_void>) {
        if !arg.cast::<Self>().is_null() {
            arg.cast::<Self>().destroy();
            rt::operator_delete(arg);
        }
    }

    pub unsafe fn deleter_plain(p0: *mut rt::c_void) { Self::deleter(Ptr::new(p0)) }
}

rt::forward!(DeleteCounter as NewWithZone<Ptr<i32>, false, (), (), (), false>: new(deleted: Ptr<i32>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSharedManagedTag {
    pub dummy: i32,
}

impl WithSharedManagedTag {
    #[inline]
    pub unsafe fn new(dummy: i32) -> Self { Self { dummy } }

    #[inline]
    pub unsafe fn dummy(&self) -> i32 { self.dummy }
}

rt::forward!(WithSharedManagedTag as NewWithZone<i32, false, (), (), (), false>: new(dummy: i32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTestGCCausesDestructionTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestGCCausesDestructionTest, base: InternalTestWithIsolate);

impl ManagedTestGCCausesDestructionTest {
    pub unsafe fn test_body(&self) {
        let mut deleted1: i32 = 0;
        let mut deleted2: i32 = 0;
        rt::scoped!(unique_ptr<DeleteCounter, default_delete<DeleteCounter>>, d2 = make_unique::<_, unique_ptr<DeleteCounter, default_delete<DeleteCounter>>>(DeleteCounter::new(deleted2.p())));
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            use_!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                self.isolate(),
                0,
                make_shared_with_arg(deleted1.p()),
                AllocationType::Young
            ))));
        }
        // We need to invoke GC without stack, otherwise the objects may survive.
        rt::object!(scope = DisableConservativeStackScanningScopeForTesting::construct(self.isolate().heap_mut()));
        invoke_memory_reducing_major_gcs(self.isolate());
        check_eq!(1, deleted1, c"1 == deleted1");
        check_eq!(0, deleted2, c"0 == deleted2");
        d2.reset::<(), (), (), ()>(Ptr::null());
        check_eq!(1, deleted2, c"1 == deleted2");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GCCausesDestruction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/managed-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    44,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".p(),
                44,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".p(),
                44,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrManagedTestGCCausesDestructionTest>(
                    TestFactoryImpl::<ManagedTestGCCausesDestructionTest>::new_managed_test_gc_causes_destruction_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ManagedTestGCCausesDestructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_TEST_GC_CAUSES_DESTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestGCCausesDestructionTestVtable {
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
pub struct ManagedTestCppGCManagedGCCausesDestructionTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestCppGCManagedGCCausesDestructionTest, base: InternalTestWithIsolate);

impl ManagedTestCppGCManagedGCCausesDestructionTest {
    pub unsafe fn test_body(&self) {
        let mut deleted: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            use_!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                self.isolate(),
                0,
                make_shared_with_arg(deleted.p()),
                AllocationType::Young
            ))));
        }
        rt::object!(scope = DisableConservativeStackScanningScopeForTesting::construct(self.isolate().heap_mut()));
        invoke_memory_reducing_major_gcs(self.isolate());
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_managed_test_cpp_gc_managed_gc_causes_destruction_test_test_info() {
    *MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppGCManagedGCCausesDestruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 64), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrManagedTestCppGCManagedGCCausesDestructionTest>(TestFactoryImpl::<ManagedTestCppGCManagedGCCausesDestructionTest>::new_managed_test_cpp_gc_managed_gc_causes_destruction_test())).0).release().cast())
    };
}

impl ManagedTestCppGCManagedGCCausesDestructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MANAGED_TEST_CPP_GC_MANAGED_GC_CAUSES_DESTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestCppGCManagedGCCausesDestructionTestVtable {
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
pub struct ManagedTestDisposeCausesDestruction1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestDisposeCausesDestruction1Test, base: InternalTestWithIsolate);

impl ManagedTestDisposeCausesDestruction1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.isolate().array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        isolate.enter();
        let mut deleted1: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            use_!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate,
                0,
                make_shared_with_arg(deleted1.p()),
                AllocationType::Young
            ))));
        }
        isolate.exit();
        isolate.dispose();
        check_eq!(1, deleted1, c"1 == deleted1");
    }
}

pub static MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_causes_destruction1_test_test_info() {
    *MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0), c"DisposeCausesDestruction1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 78), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrManagedTestDisposeCausesDestruction1Test>(TestFactoryImpl::<ManagedTestDisposeCausesDestruction1Test>::new_managed_test_dispose_causes_destruction1_test())).0).release().cast())
    };
}

impl ManagedTestDisposeCausesDestruction1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestDisposeCausesDestruction1TestVtable {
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
pub struct ManagedTestDisposeCausesDestruction2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestDisposeCausesDestruction2Test, base: InternalTestWithIsolate);

impl ManagedTestDisposeCausesDestruction2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.isolate().array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        isolate.enter();
        let mut deleted1: i32 = 0;
        let mut deleted2: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            use_!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate,
                0,
                make_shared_with_arg(deleted1.p()),
                AllocationType::Young
            ))));
        }
        let d2 = rt::new_at(
            rt::operator_new(size_of::<DeleteCounter>()).cast::<DeleteCounter>(),
            DeleteCounter::new(deleted2.p()),
        );
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(0, d2.cast(), Some(DeleteCounter::deleter_plain), SharedFlag::new(false)),
        );
        i_isolate.register_managed_ptr_destructor(destructor);
        isolate.exit();
        isolate.dispose();
        check_eq!(1, deleted1, c"1 == deleted1");
        check_eq!(1, deleted2, c"1 == deleted2");
    }
}

pub static MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_causes_destruction2_test_test_info() {
    *MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0), c"DisposeCausesDestruction2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 96), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrManagedTestDisposeCausesDestruction2Test>(TestFactoryImpl::<ManagedTestDisposeCausesDestruction2Test>::new_managed_test_dispose_causes_destruction2_test())).0).release().cast())
    };
}

impl ManagedTestDisposeCausesDestruction2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MANAGED_TEST_DISPOSE_CAUSES_DESTRUCTION2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestDisposeCausesDestruction2TestVtable {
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
pub struct ManagedTestDisposeWithAnotherSharedPtrTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestDisposeWithAnotherSharedPtrTest, base: InternalTestWithIsolate);

impl ManagedTestDisposeWithAnotherSharedPtrTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.isolate().array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        isolate.enter();
        let mut deleted1: i32 = 0;
        {
            rt::scoped!(shared_ptr<DeleteCounter>, shared = make_shared_with_arg::<DeleteCounter, _, _>(deleted1.p()));
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                use_!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                    i_isolate,
                    0,
                    shared_ptr::new_copy(shared),
                    AllocationType::Young
                ))));
            }
            isolate.exit();
            isolate.dispose();
            check_eq!(0, deleted1, c"0 == deleted1");
        }
        // Should be deleted after the second shared pointer is destroyed.
        check_eq!(1, deleted1, c"1 == deleted1");
    }
}

pub static MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_with_another_shared_ptr_test_test_info() {
    *MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0), c"DisposeWithAnotherSharedPtr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 121), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrManagedTestDisposeWithAnotherSharedPtrTest>(TestFactoryImpl::<ManagedTestDisposeWithAnotherSharedPtrTest>::new_managed_test_dispose_with_another_shared_ptr_test())).0).release().cast())
    };
}

impl ManagedTestDisposeWithAnotherSharedPtrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MANAGED_TEST_DISPOSE_WITH_ANOTHER_SHARED_PTR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestDisposeWithAnotherSharedPtrTestVtable {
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
pub struct TestWithZoneDisposeAcrossIsolatesSharedTest {
    pub base: TestWithZone,
}

rt::derives!(TestWithZoneDisposeAcrossIsolatesSharedTest, base: TestWithZone);

impl TestWithZoneDisposeAcrossIsolatesSharedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(shared_heap_flag_scope = FlagScope::<bool>::construct(V8_FLAGS.p().shared_heap.p(), true));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1.cast::<isolate::Isolate>();
        isolate1.enter();
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            let isolate2 = Isolate::make(create_params);
            let i_isolate2 = isolate2.cast::<isolate::Isolate>();
            isolate2.enter();
            let managed1: DirectHandleWithSharedManagedTag = {
                let _scope2 = rt::scoped(HandleScope::new(i_isolate2));
                rt::scoped!(
                    shared_ptr<WithSharedManagedTag>,
                    shared = make_shared_with_arg::<WithSharedManagedTag, _, _>(42)
                );
                let managed2 = Managed::<WithSharedManagedTag>::from(
                    i_isolate2,
                    size_of::<WithSharedManagedTag>(),
                    shared_ptr::new_copy(shared),
                    AllocationType::SharedOld,
                );
                check_eq!(
                    Ptr::to(&mut rt::scoped(managed2.arrow().arrow().arrow().ptr()).0).arrow().dummy(),
                    42,
                    c"managed2->ptr()->dummy() == 42"
                );
                isolate2.exit();
                check_eq!(
                    Ptr::to(&mut rt::scoped(managed2.arrow().arrow().arrow().ptr()).0).arrow().dummy(),
                    42,
                    c"managed2->ptr()->dummy() == 42"
                );
                DirectHandleWithSharedManagedTag::with_object(managed2.deref(), i_isolate1)
            };
            isolate2.dispose();
            check_eq!(
                Ptr::to(&mut rt::scoped(managed1.arrow().arrow().arrow().ptr()).0).arrow().dummy(),
                42,
                c"managed1->ptr()->dummy() == 42"
            );
        }
        isolate1.exit();
        isolate1.dispose();
        if !create_params.array_buffer_allocator.is_null() {
            create_params.array_buffer_allocator.delete();
        }
    }
}

pub static TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_with_zone_dispose_across_isolates_shared_test_test_info() {
    *TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithZone".p(), rt::zeroed!(allocator<i8>))).0), c"DisposeAcrossIsolatesShared".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 144)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 144), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 144), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithZoneDisposeAcrossIsolatesSharedTest>(TestFactoryImpl::<TestWithZoneDisposeAcrossIsolatesSharedTest>::new_test_with_zone_dispose_across_isolates_shared_test())).0).release().cast())
    };
}

impl TestWithZoneDisposeAcrossIsolatesSharedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TEST_WITH_ZONE_DISPOSE_ACROSS_ISOLATES_SHARED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithZoneDisposeAcrossIsolatesSharedTestVtable {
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
pub struct ManagedTestDisposeAcrossIsolatesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestDisposeAcrossIsolatesTest, base: InternalTestWithIsolate);

impl ManagedTestDisposeAcrossIsolatesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.isolate().array_buffer_allocator();
        let mut deleted: i32 = 0;
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1.cast::<isolate::Isolate>();
        isolate1.enter();
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            rt::scoped!(shared_ptr<DeleteCounter>, shared = make_shared_with_arg::<DeleteCounter, _, _>(deleted.p()));
            use_2!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate1,
                0,
                shared_ptr::new_copy(shared),
                AllocationType::Young
            ))));
            let isolate2 = Isolate::make(create_params);
            let i_isolate2 = isolate2.cast::<isolate::Isolate>();
            isolate2.enter();
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate2));
                use_2!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                    i_isolate2,
                    0,
                    shared_ptr::new_copy(shared),
                    AllocationType::Young
                ))));
                shared.reset();
            }
            isolate2.exit();
            isolate2.dispose();
            // The DeleteCounter is kept alive by the CppGCManaged in the first isolate.
            check_eq!(0, deleted, c"0 == deleted");
        }
        // Should be deleted after the first isolate is destroyed.
        isolate1.exit();
        isolate1.dispose();
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_managed_test_dispose_across_isolates_test_test_info() {
    *MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0), c"DisposeAcrossIsolates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 186)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 186), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 186), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrManagedTestDisposeAcrossIsolatesTest>(TestFactoryImpl::<ManagedTestDisposeAcrossIsolatesTest>::new_managed_test_dispose_across_isolates_test())).0).release().cast())
    };
}

impl ManagedTestDisposeAcrossIsolatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_TEST_DISPOSE_ACROSS_ISOLATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestDisposeAcrossIsolatesTestVtable {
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
pub struct ManagedTestCollectAcrossIsolatesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestCollectAcrossIsolatesTest, base: InternalTestWithIsolate);

impl ManagedTestCollectAcrossIsolatesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.isolate().array_buffer_allocator();
        let mut deleted: i32 = 0;
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1.cast::<isolate::Isolate>();
        isolate1.enter();
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            rt::scoped!(shared_ptr<DeleteCounter>, shared = make_shared_with_arg::<DeleteCounter, _, _>(deleted.p()));
            use_2!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                i_isolate1,
                0,
                shared_ptr::new_copy(shared),
                AllocationType::Young
            ))));
            let isolate2 = Isolate::make(create_params);
            let i_isolate2 = isolate2.cast::<isolate::Isolate>();
            isolate2.enter();
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate2));
                use_2!(Use::new(Ptr::to(&mut CppGCManaged::<DeleteCounter>::create(
                    i_isolate2,
                    0,
                    shared_ptr::new_copy(shared),
                    AllocationType::Young
                ))));
                shared.reset();
            }
            invoke_memory_reducing_major_gcs(i_isolate2);
            check_eq!(0, deleted, c"0 == deleted");
            isolate2.exit();
            isolate2.dispose();
            check_eq!(0, deleted, c"0 == deleted");
        }
        // Should be deleted after the first isolate is destroyed.
        // We need to invoke GC without stack, otherwise the object may survive.
        {
            rt::object!(scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate1.heap_mut()));
            invoke_memory_reducing_major_gcs(i_isolate1);
        }
        check_eq!(1, deleted, c"1 == deleted");
        isolate1.exit();
        isolate1.dispose();
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_managed_test_collect_across_isolates_test_test_info() {
    *MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectAcrossIsolates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/managed-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 219), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/managed-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrManagedTestCollectAcrossIsolatesTest>(TestFactoryImpl::<ManagedTestCollectAcrossIsolatesTest>::new_managed_test_collect_across_isolates_test())).0).release().cast())
    };
}

impl ManagedTestCollectAcrossIsolatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_TEST_COLLECT_ACROSS_ISOLATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ManagedTestCollectAcrossIsolatesTestVtable {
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
pub struct ManagedTestTrustedManagedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ManagedTestTrustedManagedTest, base: InternalTestWithIsolate);

impl ManagedTestTrustedManagedTest {
    pub unsafe fn test_body(&self) {
        let mut deleted: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            rt::scoped!(shared_ptr<DeleteCounter>, shared = make_shared_with_arg::<DeleteCounter, _, _>(deleted.p()));
            let expected = shared.get();
            check_eq!(1, shared.use_count(), c"1 == shared.use_count()");
            let trusted_managed =
                TrustedManaged::<DeleteCounter>::from(self.isolate(), 0, shared_ptr::new_copy(shared));
            check_eq!(2, shared.use_count(), c"2 == shared.use_count()");
            check_eq!(
                expected,
                (*trusted_managed.arrow().arrow().arrow()).raw(DisallowGarbageCollection::new()),
                c"expected == trusted_managed->raw(DisallowGarbageCollection{})"
            );
            check_eq!(
                expected,
                trusted_managed.arrow().arrow().arrow().unsafe_raw(),
                c"expected == trusted_managed->unsafe_raw()"
            );
            check_eq!(2, shared.use_count(), c"2 == shared.use_count()");
            {
                rt::scoped!(shared_ptr<DeleteCounter>, copy = trusted_managed.arrow().arrow().arrow().get());
                check_eq!(expected, copy.get(), c"expected == copy.get()");
                check_eq!(3, shared.use_count(), c"3 == shared.use_count()");
            }
            check_eq!(2, shared.use_count(), c"2 == shared.use_count()");
            shared.reset();
            check_eq!(0, deleted, c"0 == deleted");
            invoke_memory_reducing_major_gcs(self.isolate());
            check_eq!(0, deleted, c"0 == deleted");
            check_eq!(
                expected,
                (*trusted_managed.arrow().arrow().arrow()).raw(DisallowGarbageCollection::new()),
                c"expected == trusted_managed->raw(DisallowGarbageCollection{})"
            );
            check_eq!(
                expected,
                trusted_managed.arrow().arrow().arrow().unsafe_raw(),
                c"expected == trusted_managed->unsafe_raw()"
            );
        }
        rt::object!(scope = DisableConservativeStackScanningScopeForTesting::construct(self.isolate().heap_mut()));
        invoke_memory_reducing_major_gcs(self.isolate());
        check_eq!(1, deleted, c"1 == deleted");
    }
}

pub static MANAGED_TEST_TRUSTED_MANAGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_managed_test_trusted_managed_test_test_info() {
    *MANAGED_TEST_TRUSTED_MANAGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ManagedTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrustedManaged".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/managed-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    259,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".p(),
                259,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/managed-unittest.cc".p(),
                259,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrManagedTestTrustedManagedTest>(
                    TestFactoryImpl::<ManagedTestTrustedManagedTest>::new_managed_test_trusted_managed_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ManagedTestTrustedManagedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_TEST_TRUSTED_MANAGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
        type_info: ptr::null(),
        slots: ManagedTestTrustedManagedTestVtable {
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
