// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-transition-array-unittest.cc

use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5a2a_65a2a, __Cr_unique_ptr_7adc_67adc, __Cr_unique_ptr_ConcurrentSearchThread_e31f8,
    make_unique_T_712, unique_ptr_07f7, unique_ptr_3cf6, unique_ptr_6793, unique_ptr_PersistentHandles,
    unique_ptr_d30d,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_f628d};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::thread_kind;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{OMIT_TRANSITION, PROPERTY_TRANSITION, SIMPLE_PROPERTY_TRANSITION};
use crate::src::objects::property_details::{NONE, Representation, property_constness, property_kind};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    TestTransitionsAccessor, WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// Background search thread class
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    // protected instead of private due to having a subclass.
    pub heap_: *mut Heap,
    pub background_thread_started_: *mut Semaphore,
    pub ph_: unique_ptr_PersistentHandles,
    pub name_: Handle<Name>,
    pub map_: Handle<Map>,
    pub result_map_: __Cr_optional_15d95<Handle<Map>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchThread),
    pub delete: unsafe fn(*mut ConcurrentSearchThread),
    pub Run: unsafe fn(*mut ConcurrentSearchThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentSearchThread),
    pub Dispatch: unsafe fn(*mut ConcurrentSearchThread),
}

pub static ConcurrentSearchThread_VTABLE: rt::Const<(rt::VTable<ConcurrentSearchThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSearchThread_vtable {
            destroy: ConcurrentSearchThread::dtor,
            delete: |p0| unsafe {
                ConcurrentSearchThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentSearchThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentSearchThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ConcurrentSearchThread_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        background_thread_started: *mut Semaphore,
        mut ph: unique_ptr_PersistentHandles,
        name: Handle<Name>,
        map: Handle<Map>,
        result_map: __Cr_optional_15d95<Handle<Map>>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentSearchThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).background_thread_started_ = background_thread_started;
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).name_ = name;
        (*this).map_ = map;
        (*this).result_map_ = result_map;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _scope = rt::scoped(UnparkedScope::new(local_heap));
        Semaphore::Signal((*this).background_thread_started_);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            TransitionsAccessor::SearchTransition(
                &mut TransitionsAccessor::new(
                    Heap::isolate((*this).heap_),
                    (*this).map_.internal_op_deref_const_a21ff(),
                    true,
                ),
                (*this).name_.internal_op_deref_const_a21ff(),
                property_kind::kData,
                NONE,
            ),
            if (*this).result_map_.__Cr_to_bool_const_b2e93() {
                (*__Cr_optional_15d95::<Handle<Map>>::__Cr_op_deref_67575(&raw mut (*this).result_map_))
                    .internal_op_deref_const_a21ff()
            } else {
                internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new()
            },
        );
        rt::check!(_cmp, V8_Fatal, c"TransitionsAccessor(heap_->isolate(), *map_, true) .SearchTransition(*name_, PropertyKind::kData, NONE) == result_map_ ? **result_map_ : Tagged<Map>()");
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap_ }
}

/// Background search thread class that creates the transitions accessor before
/// the main thread modifies the TransitionArray, and searches the transition
/// only after the main thread finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchOnOutdatedAccessorThread {
    pub base: ConcurrentSearchThread,
    pub main_thread_finished_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchOnOutdatedAccessorThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub delete: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub Run: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub Dispatch: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
}

pub static ConcurrentSearchOnOutdatedAccessorThread_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSearchOnOutdatedAccessorThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSearchOnOutdatedAccessorThread_vtable {
        destroy: ConcurrentSearchOnOutdatedAccessorThread::dtor,
        delete: |p0| unsafe {
            ConcurrentSearchOnOutdatedAccessorThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ConcurrentSearchOnOutdatedAccessorThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ConcurrentSearchOnOutdatedAccessorThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentSearchThread::dtor(this as *mut ConcurrentSearchThread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        background_thread_started: *mut Semaphore,
        main_thread_finished: *mut Semaphore,
        mut ph: unique_ptr_PersistentHandles,
        name: Handle<Name>,
        map: Handle<Map>,
        result_map: Handle<Map>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        ConcurrentSearchThread::ctor(
            this as *mut ConcurrentSearchThread,
            heap,
            background_thread_started,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            name,
            map,
            __Cr_optional_15d95::<Handle<Map>>::__Cr_new_T_389_124fd(result_map),
        );
        (*this).base.base.vptr =
            &raw const ConcurrentSearchOnOutdatedAccessorThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).main_thread_finished_ = main_thread_finished;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).base.heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).base.ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _scope = rt::scoped(UnparkedScope::new(local_heap));
        Semaphore::Signal((*this).base.background_thread_started_);
        Semaphore::Wait((*this).main_thread_finished_);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            TransitionsAccessor::SearchTransition(
                &mut TransitionsAccessor::new(
                    Heap::isolate(ConcurrentSearchThread::heap(this as *mut ConcurrentSearchThread)),
                    (*this).base.map_.internal_op_deref_const_a21ff(),
                    true,
                ),
                (*this).base.name_.internal_op_deref_const_a21ff(),
                property_kind::kData,
                NONE,
            ),
            if (*this).base.result_map_.__Cr_to_bool_const_b2e93() {
                (*__Cr_optional_15d95::<Handle<Map>>::__Cr_op_deref_67575(&raw mut (*this).base.result_map_))
                    .internal_op_deref_const_a21ff()
            } else {
                internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new()
            },
        );
        rt::check!(_cmp, V8_Fatal, c"TransitionsAccessor(heap()->isolate(), *map_, true) .SearchTransition(*name_, PropertyKind::kData, NONE) == result_map_ ? **result_map_ : Tagged<Map>()");
    }
}

/// Search on the main thread and in the background thread at the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test),
    pub SetUp: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test),
    pub TearDown: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test),
    pub TestBody: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_vtable {
        destroy: ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Search on the main thread and in the background thread at the same time.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name".as_ptr(),
        );
        let attributes = NONE;
        let kind = property_kind::kData;
        // Set map0 to be a full transition array with transition 'name' to map1.
        let map0 = Map::Create(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let map1 = Map::CopyWithField(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
            FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            attributes,
            property_constness::kMutable,
            Representation::Tagged(),
            OMIT_TRANSITION,
        )
        .ToHandleChecked();
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map1),
            PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let persistent_name =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name));
        let persistent_map0 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map0);
        let persistent_result_map1 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map1);
        rt::local!(background_thread_started, Semaphore);
        Semaphore::ctor(background_thread_started, 0);
        let _background_thread_started = rt::guard(background_thread_started);
        // Pass persistent handles to background thread.
        let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::ctor(
            p_1,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            background_thread_started,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_name,
            persistent_map0,
            __Cr_optional_15d95::<Handle<Map>>::__Cr_new_T_389_124fd(persistent_result_map1),
        );
        let mut thread = __Cr_unique_ptr_ConcurrentSearchThread_e31f8::new_165(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(background_thread_started);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_a21ff(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name.internal_op_deref_const_a21ff(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name, kind, attributes) .ToHandleChecked()");
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_test_info_() {
    *ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07f7);
        string::ctor_0(t_1.p(), c"ConcurrentTransitionArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FullFieldTransitions_OnlySearch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_07f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test>,
                >(TestFactoryImpl::<
                    ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test,
                >::internal_new_e5c23());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTest_FullFieldTransitions_OnlySearch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Search and insert on the main thread, while the background thread searches at
/// the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_Test),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_Test),
    pub SetUp: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_Test),
    pub TearDown: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_Test),
    pub TestBody: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentTransitionArrayTest_FullFieldTransitions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTest_FullFieldTransitions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTest_FullFieldTransitions_Test_vtable {
        destroy: ConcurrentTransitionArrayTest_FullFieldTransitions_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTest_FullFieldTransitions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentTransitionArrayTest_FullFieldTransitions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentTransitionArrayTest_FullFieldTransitions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentTransitionArrayTest_FullFieldTransitions_Test_VTABLE.0.0.slots as *const rt::Table;
        // Search and insert on the main thread, while the background thread searches at
        // the same time.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name1 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name1".as_ptr(),
        );
        let name2 = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name2".as_ptr(),
        ));
        let attributes = NONE;
        let kind = property_kind::kData;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::Create(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let map1 = Map::CopyWithField(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            attributes,
            property_constness::kMutable,
            Representation::Tagged(),
            OMIT_TRANSITION,
        )
        .ToHandleChecked();
        let map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                DirectHandle::<Name>::new_T_669::<String_>(name2),
                FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map1),
            PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let persistent_name1 =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name1));
        let persistent_map0 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map0);
        let persistent_result_map1 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map1);
        rt::local!(background_thread_started, Semaphore);
        Semaphore::ctor(background_thread_started, 0);
        let _background_thread_started = rt::guard(background_thread_started);
        // Pass persistent handles to background thread.
        let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::ctor(
            p_1,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            background_thread_started,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_name1,
            persistent_map0,
            __Cr_optional_15d95::<Handle<Map>>::__Cr_new_T_389_124fd(persistent_result_map1),
        );
        let mut thread = __Cr_unique_ptr_ConcurrentSearchThread_e31f8::new_165(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(background_thread_started);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_a21ff(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name1.internal_op_deref_const_a21ff(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::new_T_669::<String_>(name2),
            map2,
            PROPERTY_TRANSITION,
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map2.internal_op_deref_const_6bcd5(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name2.internal_op_deref_const_6bcd5(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentTransitionArrayTest_FullFieldTransitions_Test_test_info_() {
    *ConcurrentTransitionArrayTest_FullFieldTransitions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5a2a_65a2a);
        string::ctor_0(t_1.p(), c"ConcurrentTransitionArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                141,
            ),
            __Cr_unique_ptr_5a2a_65a2a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentTransitionArrayTest_FullFieldTransitions_Test>>(
                    TestFactoryImpl::<ConcurrentTransitionArrayTest_FullFieldTransitions_Test>::internal_new_14dc8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTest_FullFieldTransitions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Search and insert on the main thread which changes the encoding from kWeakRef
/// to kFullTransitionArray, while the background thread searches at the same
/// time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test),
    pub SetUp: unsafe fn(*mut ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test),
    pub TearDown: unsafe fn(*mut ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test),
    pub TestBody: unsafe fn(*mut ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_vtable {
        destroy: ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread which changes the encoding from kWeakRef
        // to kFullTransitionArray, while the background thread searches at the same
        // time.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name1 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name1".as_ptr(),
        );
        let name2 = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name2".as_ptr(),
        ));
        let attributes = NONE;
        let kind = property_kind::kData;
        // Set map0 to be a simple transition array with transition 'name1' to map1.
        let map0 = Map::Create(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let map1 = Map::CopyWithField(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            attributes,
            property_constness::kMutable,
            Representation::Tagged(),
            OMIT_TRANSITION,
        )
        .ToHandleChecked();
        let map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                DirectHandle::<Name>::new_T_669::<String_>(name2),
                FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map1),
            SIMPLE_PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsWeakRefEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsWeakRefEncoding()"
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let persistent_name1 =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name1));
        let persistent_map0 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map0);
        let persistent_result_map1 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map1);
        rt::local!(background_thread_started, Semaphore);
        Semaphore::ctor(background_thread_started, 0);
        let _background_thread_started = rt::guard(background_thread_started);
        // Pass persistent handles to background thread.
        let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::ctor(
            p_1,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            background_thread_started,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_name1,
            persistent_map0,
            __Cr_optional_15d95::<Handle<Map>>::__Cr_new_T_389_124fd(persistent_result_map1),
        );
        let mut thread = __Cr_unique_ptr_ConcurrentSearchThread_e31f8::new_165(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(background_thread_started);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_a21ff(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name1.internal_op_deref_const_a21ff(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::new_T_669::<String_>(name2),
            map2,
            SIMPLE_PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map2.internal_op_deref_const_6bcd5(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name2.internal_op_deref_const_6bcd5(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_test_info_() {
    *ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6793);
        string::ctor_0(t_1.p(), c"ConcurrentTransitionArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakRefToFullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_6793::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test>,
                >(TestFactoryImpl::<
                    ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test,
                >::internal_new_6434a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTest_WeakRefToFullFieldTransitions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Search and insert on the main thread, while the background thread searches at
/// the same time. In this case, we have a kFullTransitionArray with enough slack
/// when we are concurrently writing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test),
    pub SetUp: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test),
    pub TearDown: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test),
    pub TestBody: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_vtable {
        destroy: ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread, while the background thread searches at
        // the same time. In this case, we have a kFullTransitionArray with enough slack
        // when we are concurrently writing.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name1 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name1".as_ptr(),
        );
        let name2 = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name2".as_ptr(),
        ));
        let name3 = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name3".as_ptr(),
        ));
        let attributes = NONE;
        let kind = property_kind::kData;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::Create(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let map1 = Map::CopyWithField(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            attributes,
            property_constness::kMutable,
            Representation::Tagged(),
            OMIT_TRANSITION,
        )
        .ToHandleChecked();
        let map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                DirectHandle::<Name>::new_T_669::<String_>(name2),
                FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        let map3 = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                DirectHandle::<Name>::new_T_669::<String_>(name3),
                FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map1),
            PROPERTY_TRANSITION,
        );
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::new_T_669::<String_>(name2),
            map2,
            PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let persistent_name1 =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name1));
        let persistent_map0 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map0);
        let persistent_result_map1 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map1);
        rt::local!(background_thread_started, Semaphore);
        Semaphore::ctor(background_thread_started, 0);
        let _background_thread_started = rt::guard(background_thread_started);
        // Pass persistent handles to background thread.
        let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::ctor(
            p_1,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            background_thread_started,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_name1,
            persistent_map0,
            __Cr_optional_15d95::<Handle<Map>>::__Cr_new_T_389_124fd(persistent_result_map1),
        );
        let mut thread = __Cr_unique_ptr_ConcurrentSearchThread_e31f8::new_165(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(background_thread_started);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_a21ff(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name1.internal_op_deref_const_a21ff(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map2.internal_op_deref_const_6bcd5(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name2.internal_op_deref_const_6bcd5(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        // Check that we have enough slack for the 3rd insertion into the
        // TransitionArray.
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        let _cmp = CmpGEImpl_i32_i32(TestTransitionsAccessor::Capacity(&raw mut transitions), 3);
        rt::check!(_cmp, V8_Fatal, c"transitions.Capacity() >= 3");
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::new_T_669::<String_>(name3),
            map3,
            PROPERTY_TRANSITION,
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map3.internal_op_deref_const_6bcd5(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name3.internal_op_deref_const_6bcd5(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map3 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name3, kind, attributes) .ToHandleChecked()");
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_test_info_() {
    *ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d30d);
        string::ctor_0(t_1.p(), c"ConcurrentTransitionArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FullFieldTransitions_withSlack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_d30d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test>,
                >(TestFactoryImpl::<
                    ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test,
                >::internal_new_07d00());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTest_FullFieldTransitions_withSlack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Search and insert on the main thread which changes the encoding from
/// kUninitialized to kFullTransitionArray, while the background thread searches
/// at the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test),
    pub SetUp: unsafe fn(*mut ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test),
    pub TearDown: unsafe fn(*mut ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test),
    pub TestBody: unsafe fn(*mut ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_vtable {
        destroy: ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread which changes the encoding from
        // kUninitialized to kFullTransitionArray, while the background thread searches
        // at the same time.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name1 = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name1".as_ptr(),
        ));
        let name2 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name2".as_ptr(),
        );
        let attributes = NONE;
        let kind = property_kind::kData;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::Create(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                DirectHandle::<Name>::new_T_669::<String_>(name1),
                FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsUninitializedEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsUninitializedEncoding()"
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let persistent_name2 =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name2));
        let persistent_map0 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map0);
        rt::local!(background_thread_started, Semaphore);
        Semaphore::ctor(background_thread_started, 0);
        let _background_thread_started = rt::guard(background_thread_started);
        // Pass persistent handles to background thread.
        // Background thread will search for name2, guaranteed to *not* be on the map.
        let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::ctor(
            p_1,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            background_thread_started,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_name2,
            persistent_map0,
            __Cr_optional_15d95::<Handle<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let mut thread = __Cr_unique_ptr_ConcurrentSearchThread_e31f8::new_165(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(background_thread_started);
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::new_T_669::<String_>(name1),
            map1,
            PROPERTY_TRANSITION,
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_6bcd5(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name1.internal_op_deref_const_6bcd5(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_test_info_() {
    *ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3cf6);
        string::ctor_0(t_1.p(), c"ConcurrentTransitionArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UninitializedToFullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                336,
            ),
            unique_ptr_3cf6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test>,
                >(TestFactoryImpl::<
                    ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test,
                >::internal_new_1f165());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTest_UninitializedToFullFieldTransitions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// In this test the background search will hold a pointer to an old transition
/// array with no slack, while the main thread will try to insert a value into
/// it. This makes it so that the main thread will create a new array, and the
/// background thread will have a pointer to the old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test),
    pub SetUp: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test),
    pub TearDown: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test),
    pub TestBody: unsafe fn(*mut ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_vtable {
        destroy: ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // In this test the background search will hold a pointer to an old transition
        // array with no slack, while the main thread will try to insert a value into
        // it. This makes it so that the main thread will create a new array, and the
        // background thread will have a pointer to the old one.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let name1 = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name1".as_ptr(),
        );
        let name2 = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"name2".as_ptr(),
        ));
        let attributes = NONE;
        let kind = property_kind::kData;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::Create(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let map1 = Map::CopyWithField(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            attributes,
            property_constness::kMutable,
            Representation::Tagged(),
            OMIT_TRANSITION,
        )
        .ToHandleChecked();
        let map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithField(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                DirectHandle::<Name>::new_T_669::<String_>(name2),
                FieldType::Any_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                attributes,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked(),
        );
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name1),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map1),
            PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        rt::check!(
            TestTransitionsAccessor::IsFullTransitionArrayEncoding(&raw mut transitions),
            V8_Fatal,
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let persistent_name1 =
            Handle::<Name>::new_T_172::<String_>(PersistentHandles::NewHandle_44::<String_>(ph.op_arrow(), name1));
        let persistent_map0 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map0);
        let persistent_result_map1 = PersistentHandles::NewHandle_44::<Map>(ph.op_arrow(), map1);
        rt::local!(background_thread_started, Semaphore);
        Semaphore::ctor(background_thread_started, 0);
        let _background_thread_started = rt::guard(background_thread_started);
        rt::local!(main_thread_finished, Semaphore);
        Semaphore::ctor(main_thread_finished, 0);
        let _main_thread_finished = rt::guard(main_thread_finished);
        // Pass persistent handles to background thread.
        let p_1 = rt::operator_new(size_of::<ConcurrentSearchOnOutdatedAccessorThread>())
            as *mut ConcurrentSearchOnOutdatedAccessorThread;
        ConcurrentSearchOnOutdatedAccessorThread::ctor(
            p_1,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            background_thread_started,
            main_thread_finished,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_name1,
            persistent_map0,
            persistent_result_map1,
        );
        let mut thread = __Cr_unique_ptr_ConcurrentSearchThread_e31f8::new_165(p_1 as *mut ConcurrentSearchThread);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(background_thread_started);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_a21ff(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name1.internal_op_deref_const_a21ff(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        // Check that we do not have enough slack for the 2nd insertion into the
        // TransitionArray.
        let mut transitions = TestTransitionsAccessor::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(TestTransitionsAccessor::Capacity(&raw mut transitions), 1);
        rt::check!(_cmp, V8_Fatal, c"transitions.Capacity() == 1");
        TransitionsAccessor::Insert(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
            DirectHandle::<Name>::new_T_669::<String_>(name2),
            map2,
            PROPERTY_TRANSITION,
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map2.internal_op_deref_const_6bcd5(),
            TransitionsAccessor::SearchTransition_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<Map>::internal_new_T_674_f08ef(map0),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name2.internal_op_deref_const_6bcd5(),
                ),
                kind,
                attributes,
            )
            .ToHandleChecked()
            .internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        Semaphore::Signal(main_thread_finished);
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_test_info_() {
    *ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7adc_67adc);
        string::ctor_0(t_1.p(), c"ConcurrentTransitionArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FullFieldTransitions_BackgroundSearchOldPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                389,
            ),
            __Cr_unique_ptr_7adc_67adc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test>,
                >(TestFactoryImpl::<
                    ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test,
                >::internal_new_dc657());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTest_FullFieldTransitions_BackgroundSearchOldPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
