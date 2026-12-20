// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/iterators-unittest.cc

use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_bb24_6bb24, __Cr_unique_ptr_fc69_afc69, make_unique_T_712, unique_ptr_0a40, unique_ptr_1f93,
    unique_ptr_317c, unique_ptr_6626, unique_ptr_7562, unique_ptr_c307, unique_ptr_eab3,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Handle_HeapObject;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_77f3f};
use crate::src::common::globals::{allocation_type, kMaxRegularHeapObjectSize};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::combined_heap::{CombinedHeapObjectIterator, IsValidHeapObject};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectIterator, PagedSpaceIterator};
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpace, SharedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::heap::spaces::SpaceIterator;
use crate::src::objects::elements_kind::{HOLEY_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::src::base::logging::{CmpNEImpl_Space_ptr_BaseSpace_ptr, CmpNEImpl_e066};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn TestIterator_CombinedHeapObjectIterator(it: *mut CombinedHeapObjectIterator) {
    while !CombinedHeapObjectIterator::Next(it).is_null() {}
    for _ in 0..20i32 {
        rt::check!(CombinedHeapObjectIterator::Next(it).is_null(), V8_Fatal, c"it.Next().is_null()");
    }
}

pub unsafe fn TestIterator_HeapObjectIterator(it: *mut HeapObjectIterator) {
    while !HeapObjectIterator::Next(it).is_null() {}
    for _ in 0..20i32 {
        rt::check!(HeapObjectIterator::Next(it).is_null(), V8_Fatal, c"it.Next().is_null()");
    }
}

pub unsafe fn TestIterator_ReadOnlyHeapObjectIterator(mut it: ReadOnlyHeapObjectIterator) {
    while !ReadOnlyHeapObjectIterator::Next(&raw mut it).is_null() {}
    for _ in 0..20i32 {
        rt::check!(ReadOnlyHeapObjectIterator::Next(&raw mut it).is_null(), V8_Fatal, c"it.Next().is_null()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_HeapObjectIteratorNullPastEnd_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_HeapObjectIteratorNullPastEnd_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_HeapObjectIteratorNullPastEnd_Test),
    pub delete: unsafe fn(*mut IteratorsTest_HeapObjectIteratorNullPastEnd_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_HeapObjectIteratorNullPastEnd_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_HeapObjectIteratorNullPastEnd_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_HeapObjectIteratorNullPastEnd_Test),
    pub Setup:
        unsafe fn(*mut IteratorsTest_HeapObjectIteratorNullPastEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_HeapObjectIteratorNullPastEnd_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_HeapObjectIteratorNullPastEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_HeapObjectIteratorNullPastEnd_Test_vtable {
        destroy: IteratorsTest_HeapObjectIteratorNullPastEnd_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_HeapObjectIteratorNullPastEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_HeapObjectIteratorNullPastEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_HeapObjectIteratorNullPastEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_HeapObjectIteratorNullPastEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, HeapObjectIterator);
            HeapObjectIterator::ctor(
                t_1.p(),
                Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HeapObjectIterator::kNoFiltering,
            );
            TestIterator_HeapObjectIterator(t_1.live());
        }
    }
}

pub static IteratorsTest_HeapObjectIteratorNullPastEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_HeapObjectIteratorNullPastEnd_Test_test_info_() {
    *IteratorsTest_HeapObjectIteratorNullPastEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fc69_afc69);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                32,
            ),
            __Cr_unique_ptr_fc69_afc69::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_HeapObjectIteratorNullPastEnd_Test>>(
                    TestFactoryImpl::<IteratorsTest_HeapObjectIteratorNullPastEnd_Test>::internal_new_5b7e1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_HeapObjectIteratorNullPastEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test),
    pub delete: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test),
    pub Setup: unsafe fn(
        *mut IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_vtable {
        destroy: IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestIterator_ReadOnlyHeapObjectIterator({
            rt::local!(v_1, ReadOnlyHeapObjectIterator);
            ReadOnlyHeapObjectIterator::ctor(
                v_1,
                Isolate::read_only_heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            );
            *v_1
        });
    }
}

pub static IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_test_info_() {
    *IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c307);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlyHeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_c307::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test>>(
                    TestFactoryImpl::<IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test>::internal_new_59168(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_ReadOnlyHeapObjectIteratorNullPastEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test),
    pub delete: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test),
    pub Setup: unsafe fn(
        *mut IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_vtable {
        destroy: IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_1, CombinedHeapObjectIterator);
            CombinedHeapObjectIterator::ctor(
                t_1.p(),
                Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HeapObjectIterator::kNoFiltering,
            );
            TestIterator_CombinedHeapObjectIterator(t_1.live());
        }
    }
}

pub static IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_test_info_() {
    *IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombinedHeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                43,
            ),
            unique_ptr_1f93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test>>(
                    TestFactoryImpl::<IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test>::internal_new_08a95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_CombinedHeapObjectIteratorNullPastEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

/// An arbitrary object guaranteed to live on the non-read-only heap.
pub unsafe fn CreateWritableObject(isolate: *mut crate::include::v8_isolate::Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(
        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&Object::New(isolate)), false)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_ReadOnlyHeapObjectIterator_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_ReadOnlyHeapObjectIterator_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIterator_Test),
    pub delete: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIterator_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIterator_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIterator_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIterator_Test),
    pub Setup: unsafe fn(*mut IteratorsTest_ReadOnlyHeapObjectIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_ReadOnlyHeapObjectIterator_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_ReadOnlyHeapObjectIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_ReadOnlyHeapObjectIterator_Test_vtable {
        destroy: IteratorsTest_ReadOnlyHeapObjectIterator_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_ReadOnlyHeapObjectIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_ReadOnlyHeapObjectIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_ReadOnlyHeapObjectIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_ReadOnlyHeapObjectIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let sample_object = CreateWritableObject(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        rt::local!(iterator, ReadOnlyHeapObjectIterator);
        ReadOnlyHeapObjectIterator::ctor(
            iterator,
            Isolate::read_only_heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
        let mut obj = ReadOnlyHeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            rt::check!(ReadOnlyHeap::Contains_Tagged_HeapObject(obj), V8_Fatal, c"ReadOnlyHeap::Contains(obj)");
            rt::check!(
                !Heap::Contains(Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)), obj),
                V8_Fatal,
                c"!i_isolate()->heap()->Contains(obj)"
            );
            let _cmp = CmpNEImpl_e066(sample_object, obj);
            rt::check!(_cmp, V8_Fatal, c"sample_object != obj");
            obj = ReadOnlyHeapObjectIterator::Next(iterator);
        }
    }
}

pub static IteratorsTest_ReadOnlyHeapObjectIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_ReadOnlyHeapObjectIterator_Test_test_info_() {
    *IteratorsTest_ReadOnlyHeapObjectIterator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7562);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlyHeapObjectIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_7562::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_ReadOnlyHeapObjectIterator_Test>>(
                    TestFactoryImpl::<IteratorsTest_ReadOnlyHeapObjectIterator_Test>::internal_new_87474(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_ReadOnlyHeapObjectIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_HeapObjectIterator_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_HeapObjectIterator_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_HeapObjectIterator_Test),
    pub delete: unsafe fn(*mut IteratorsTest_HeapObjectIterator_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_HeapObjectIterator_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_HeapObjectIterator_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_HeapObjectIterator_Test),
    pub Setup: unsafe fn(*mut IteratorsTest_HeapObjectIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_HeapObjectIterator_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_HeapObjectIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_HeapObjectIterator_Test_vtable {
        destroy: IteratorsTest_HeapObjectIterator_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_HeapObjectIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_HeapObjectIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_HeapObjectIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_HeapObjectIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let sample_object = CreateWritableObject(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut seen_sample_object = false;
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            rt::check!(!ReadOnlyHeap::Contains_Tagged_HeapObject(obj), V8_Fatal, c"!ReadOnlyHeap::Contains(obj)");
            rt::check!(Heap::Contains(heap, obj), V8_Fatal, c"heap->Contains(obj)");
            if sample_object.base.SafeEquals_1(obj.base) {
                seen_sample_object = true;
            }
            obj = HeapObjectIterator::Next(iterator);
        }
        rt::check!(seen_sample_object, V8_Fatal, c"seen_sample_object");
    }
}

pub static IteratorsTest_HeapObjectIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_HeapObjectIterator_Test_test_info_() {
    *IteratorsTest_HeapObjectIterator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapObjectIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_0a40::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IteratorsTest_HeapObjectIterator_Test>>(TestFactoryImpl::<
                        IteratorsTest_HeapObjectIterator_Test,
                    >::internal_new_dbf32(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_HeapObjectIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_CombinedHeapObjectIterator_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_CombinedHeapObjectIterator_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIterator_Test),
    pub delete: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIterator_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIterator_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIterator_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIterator_Test),
    pub Setup: unsafe fn(*mut IteratorsTest_CombinedHeapObjectIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_CombinedHeapObjectIterator_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_CombinedHeapObjectIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_CombinedHeapObjectIterator_Test_vtable {
        destroy: IteratorsTest_CombinedHeapObjectIterator_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_CombinedHeapObjectIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_CombinedHeapObjectIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_CombinedHeapObjectIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_CombinedHeapObjectIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let sample_object = CreateWritableObject(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        let mut seen_sample_object = false;
        rt::local!(iterator, CombinedHeapObjectIterator);
        CombinedHeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = CombinedHeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            rt::check!(IsValidHeapObject(heap, obj), V8_Fatal, c"IsValidHeapObject(heap, obj)");
            if sample_object.base.SafeEquals_1(obj.base) {
                seen_sample_object = true;
            }
            obj = CombinedHeapObjectIterator::Next(iterator);
        }
        rt::check!(seen_sample_object, V8_Fatal, c"seen_sample_object");
    }
}

pub static IteratorsTest_CombinedHeapObjectIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_CombinedHeapObjectIterator_Test_test_info_() {
    *IteratorsTest_CombinedHeapObjectIterator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6626);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombinedHeapObjectIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_6626::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_CombinedHeapObjectIterator_Test>>(
                    TestFactoryImpl::<IteratorsTest_CombinedHeapObjectIterator_Test>::internal_new_2dd08(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_CombinedHeapObjectIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_PagedSpaceIterator_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_PagedSpaceIterator_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_PagedSpaceIterator_Test),
    pub delete: unsafe fn(*mut IteratorsTest_PagedSpaceIterator_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_PagedSpaceIterator_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_PagedSpaceIterator_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_PagedSpaceIterator_Test),
    pub Setup: unsafe fn(*mut IteratorsTest_PagedSpaceIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_PagedSpaceIterator_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_PagedSpaceIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_PagedSpaceIterator_Test_vtable {
        destroy: IteratorsTest_PagedSpaceIterator_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_PagedSpaceIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_PagedSpaceIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_PagedSpaceIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_PagedSpaceIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut iterator = PagedSpaceIterator::new(heap);
        let _cmp = base_CmpEQImpl_T_T_424_77f3f::<OldSpace, PagedSpace>(
            Heap::old_space(heap),
            PagedSpaceIterator::Next(&raw mut iterator),
        );
        rt::check!(_cmp, V8_Fatal, c"heap->old_space() == iterator.Next()");
        let _cmp = base_CmpEQImpl_T_T_424_77f3f::<CodeSpace, PagedSpace>(
            Heap::code_space(heap),
            PagedSpaceIterator::Next(&raw mut iterator),
        );
        rt::check!(_cmp, V8_Fatal, c"heap->code_space() == iterator.Next()");
        if (*v8_flags.p()).shared_heap.to_bool() {
            let _cmp = base_CmpEQImpl_T_T_424_77f3f::<SharedSpace, PagedSpace>(
                Heap::shared_space(heap),
                PagedSpaceIterator::Next(&raw mut iterator),
            );
            rt::check!(_cmp, V8_Fatal, c"heap->shared_space() == iterator.Next()");
        }
        let _cmp = base_CmpEQImpl_T_T_424_77f3f::<TrustedSpace, PagedSpace>(
            Heap::trusted_space(heap),
            PagedSpaceIterator::Next(&raw mut iterator),
        );
        rt::check!(_cmp, V8_Fatal, c"heap->trusted_space() == iterator.Next()");
        if (*v8_flags.p()).shared_heap.to_bool() {
            let _cmp = base_CmpEQImpl_T_T_424_77f3f::<SharedTrustedSpace, PagedSpace>(
                Heap::shared_trusted_space(heap),
                PagedSpaceIterator::Next(&raw mut iterator),
            );
            rt::check!(_cmp, V8_Fatal, c"heap->shared_trusted_space() == iterator.Next()");
        }
        for _ in 0..20i32 {
            rt::check!(
                PagedSpaceIterator::Next(&raw mut iterator).is_null(),
                V8_Fatal,
                c"(iterator.Next()) == nullptr"
            );
        }
    }
}

pub static IteratorsTest_PagedSpaceIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_PagedSpaceIterator_Test_test_info_() {
    *IteratorsTest_PagedSpaceIterator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eab3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PagedSpaceIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_eab3::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IteratorsTest_PagedSpaceIterator_Test>>(TestFactoryImpl::<
                        IteratorsTest_PagedSpaceIterator_Test,
                    >::internal_new_889ab(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_PagedSpaceIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_SpaceIterator_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_SpaceIterator_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_SpaceIterator_Test),
    pub delete: unsafe fn(*mut IteratorsTest_SpaceIterator_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_SpaceIterator_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_SpaceIterator_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_SpaceIterator_Test),
    pub Setup: unsafe fn(*mut IteratorsTest_SpaceIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_SpaceIterator_Test_VTABLE: rt::Const<(rt::VTable<IteratorsTest_SpaceIterator_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IteratorsTest_SpaceIterator_Test_vtable {
            destroy: IteratorsTest_SpaceIterator_Test::dtor,
            delete: |p0| unsafe {
                IteratorsTest_SpaceIterator_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IteratorsTest_SpaceIterator_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IteratorsTest_SpaceIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_SpaceIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let read_only_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap(TestWithIsolate::i_isolate(
            this as *const TestWithIsolate,
        )));
        {
            rt::local!(it, SpaceIterator);
            SpaceIterator::ctor(it, Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
            let _it = rt::guard(it);
            while SpaceIterator::HasNext(it) {
                // ReadOnlySpace is not actually a Space but is instead a BaseSpace, but
                // ensure it's not been inserted incorrectly.
                let _cmp =
                    CmpNEImpl_Space_ptr_BaseSpace_ptr(SpaceIterator::Next(it), read_only_space as *mut BaseSpace);
                rt::check!(_cmp, V8_Fatal, c"it.Next() != reinterpret_cast<BaseSpace*>(read_only_space)");
            }
        }
    }
}

pub static IteratorsTest_SpaceIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_SpaceIterator_Test_test_info_() {
    *IteratorsTest_SpaceIterator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bb24_6bb24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpaceIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                112,
            ),
            __Cr_unique_ptr_bb24_6bb24::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_SpaceIterator_Test>>(TestFactoryImpl::<
                    IteratorsTest_SpaceIterator_Test,
                >::internal_new_a0886(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_SpaceIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_HeapObjectIteratorMultipleSpaces_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorsTest_HeapObjectIteratorMultipleSpaces_Test),
    pub delete: unsafe fn(*mut IteratorsTest_HeapObjectIteratorMultipleSpaces_Test),
    pub SetUp: unsafe fn(*mut IteratorsTest_HeapObjectIteratorMultipleSpaces_Test),
    pub TearDown: unsafe fn(*mut IteratorsTest_HeapObjectIteratorMultipleSpaces_Test),
    pub TestBody: unsafe fn(*mut IteratorsTest_HeapObjectIteratorMultipleSpaces_Test),
    pub Setup:
        unsafe fn(*mut IteratorsTest_HeapObjectIteratorMultipleSpaces_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_vtable {
        destroy: IteratorsTest_HeapObjectIteratorMultipleSpaces_Test::dtor,
        delete: |p0| unsafe {
            IteratorsTest_HeapObjectIteratorMultipleSpaces_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorsTest_HeapObjectIteratorMultipleSpaces_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorsTest_HeapObjectIteratorMultipleSpaces_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let heap = Isolate::heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let mut objs = vector_Handle_HeapObject::new();
        let _objs = rt::guard(&raw mut objs);
        // Allocate a JS array in Young Space and Old Space.
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut objs,
            Handle::<HeapObject>::new_T_172::<JSArray>(Factory::NewJSArray(
                factory,
                10,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            )),
        );
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut objs,
            Handle::<HeapObject>::new_T_172::<JSArray>(Factory::NewJSArray(
                factory,
                10,
                HOLEY_ELEMENTS,
                allocation_type::kOld,
            )),
        );
        // Allocate a small string in Young Space and Old Space.
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut objs,
            Handle::<HeapObject>::new_T_172::<String_>(Factory::NewStringFromStaticChars::<11>(
                factory,
                c"abcdefghij".as_ptr() as *const [i8; 11],
                allocation_type::kYoung,
            )),
        );
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut objs,
            Handle::<HeapObject>::new_T_172::<String_>(Factory::NewStringFromStaticChars::<11>(
                factory,
                c"abcdefghij".as_ptr() as *const [i8; 11],
                allocation_type::kOld,
            )),
        );
        // Allocate a large string in Large Object Space.
        let large_size = kMaxRegularHeapObjectSize + 1;
        rt::local!(large_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            large_str,
            large_size.wrapping_sub(1) as usize,
            b'a' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _large_str = rt::guard(large_str);
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut objs,
            Handle::<HeapObject>::new_T_172::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(large_str),
                    allocation_type::kOld,
                ),
            ),
        );
        // Add a Map object to check.
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut objs,
            Handle::<HeapObject>::new_T_172::<Map>(internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                HeapObject::map(
                    (*vector_Handle_HeapObject::op_index(&raw mut objs, 0)).internal_op_arrow_const_3ce6b().op_arrow(),
                ),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )),
        );
        rt::local!(found, vector_bool);
        vector_bool::ctor_bool_ref(found, vector_Handle_HeapObject::size(&raw const objs), &false);
        let _found = rt::guard(found);
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            let mut i: usize = 0;
            while i < vector_Handle_HeapObject::size(&raw const objs) {
                if HeapObject::ptr(
                    (*vector_Handle_HeapObject::op_index(&raw mut objs, i)).internal_op_arrow_const_3ce6b().op_arrow(),
                ) == obj.base.ptr()
                {
                    __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(found, i), true);
                }
                i = i.wrapping_add(1);
            }
            obj = HeapObjectIterator::Next(iterator);
        }
        let mut i: usize = 0;
        while i < vector_bool::size(found) {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new___bit_reference_vector_bool_1_0(vector_bool::op_index(
                        found, i,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                                __size_: 47,
                                _of: std::marker::PhantomData,
                            },
                            160,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"found[i]".as_ptr(),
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
            i = i.wrapping_add(1);
        }
    }
}

pub static IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_test_info_() {
    *IteratorsTest_HeapObjectIteratorMultipleSpaces_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_317c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapObjectIteratorMultipleSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_317c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorsTest_HeapObjectIteratorMultipleSpaces_Test>>(
                    TestFactoryImpl::<IteratorsTest_HeapObjectIteratorMultipleSpaces_Test>::internal_new_a45b8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTest_HeapObjectIteratorMultipleSpaces_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
