// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-prototype-unittest.cc

use crate::include::v8_maybe::Maybe;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6ef6_76ef6, __Cr_unique_ptr_ConcurrentSearchThread_7765e, make_unique_T_712,
    unique_ptr_PersistentHandles, unique_ptr_b10b, unique_ptr_de05,
};
use crate::lib::__vector::vector::vector_Handle_JSObject;
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{allocation_type, kAcquireLoad, kDontThrow, new_js_object_type, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::IsJSObjectMap;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsNull_Tagged_HeapObject;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String_};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kNumHandles: i32 = kHandleBlockSize * 2 + kHandleBlockSize / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub handles_: vector_Handle_JSObject,
    pub ph_: unique_ptr_PersistentHandles,
    pub sema_started_: *mut Semaphore,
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
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        vector_Handle_JSObject::__Cr_dtor_6810b(&raw mut (*this).handles_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut vector_Handle_JSObject,
        mut ph: unique_ptr_PersistentHandles,
        sema_started: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentSearchThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).handles_ = vector_Handle_JSObject::__Cr_new_T_8c437(handles);
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).sema_started_ = sema_started;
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
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor(scope, local_heap);
        let _scope = rt::guard(scope);
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut (*this).handles_,
                LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<JSObject>(
                    local_heap,
                    *vector_Handle_JSObject::op_index(&raw mut (*this).handles_, 0),
                ),
            );
        }
        Semaphore::Signal((*this).sema_started_);
        let mut begin_1 = vector_Handle_JSObject::begin(&raw mut (*this).handles_);
        let end_1 = vector_Handle_JSObject::end(&raw mut (*this).handles_);
        while !__Cr_op_eq_T_T_bc68b::<Handle<JSObject>>(begin_1, end_1) {
            let js_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(*begin_1.op_deref());
            // Walk up the prototype chain all the way to the top.
            let mut map = DirectHandle::<Map>::new_T_LocalHeap_ptr(
                HeapObject::map_AcquireLoadTag(
                    js_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                    kAcquireLoad,
                ),
                local_heap,
            );
            while !IsNull_Tagged_HeapObject(
                Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            ) {
                let map_prototype_map = DirectHandle::<Map>::new_T_LocalHeap_ptr(
                    HeapObject::map_AcquireLoadTag(
                        Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.op_arrow(),
                        kAcquireLoad,
                    ),
                    local_heap,
                );
                if !IsJSObjectMap(map_prototype_map.internal_op_deref_const_6bcd5()) {
                    break;
                }
                map = map_prototype_map;
            }
            __wrap_iter::<*mut Handle<JSObject>>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            vector_Handle_JSObject::size(&raw const (*this).handles_) as i32,
            kNumHandles * 2,
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(handles_.size()) == kNumHandles * 2");
    }
}

/// Test to search on a background thread, while the main thread is idle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTest_ProtoWalkBackground_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTest_ProtoWalkBackground_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_Test),
    pub delete: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_Test),
    pub SetUp: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_Test),
    pub TearDown: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_Test),
    pub TestBody: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_Test),
    pub Setup:
        unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentPrototypeTest_ProtoWalkBackground_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentPrototypeTest_ProtoWalkBackground_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentPrototypeTest_ProtoWalkBackground_Test_vtable {
        destroy: ConcurrentPrototypeTest_ProtoWalkBackground_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentPrototypeTest_ProtoWalkBackground_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentPrototypeTest_ProtoWalkBackground_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentPrototypeTest_ProtoWalkBackground_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentPrototypeTest_ProtoWalkBackground_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test to search on a background thread, while the main thread is idle.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_JSObject::new();
        let _handles = rt::guard(&raw mut handles);
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let js_object = Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
        ));
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"dummy_value".as_ptr(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut handles,
                PersistentHandles::NewHandle_44::<JSObject>(ph.op_arrow(), js_object),
            );
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        // Pass persistent handles to background thread.
        let mut thread: __Cr_unique_ptr_ConcurrentSearchThread_7765e = {
            rt::temp!(t_2, vector_Handle_JSObject);
            let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
            ConcurrentSearchThread::ctor(
                p_1,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                {
                    *t_2.p() = vector_Handle_JSObject::__Cr_new_T_8c437(&raw mut handles);
                    t_2.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
            );
            __Cr_unique_ptr_ConcurrentSearchThread_7765e::new_165(p_1)
        };
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(sema_started);
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentPrototypeTest_ProtoWalkBackground_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentPrototypeTest_ProtoWalkBackground_Test_test_info_() {
    *ConcurrentPrototypeTest_ProtoWalkBackground_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6ef6_76ef6);
        string::ctor_0(t_1.p(), c"ConcurrentPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProtoWalkBackground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                73,
            ),
            __Cr_unique_ptr_6ef6_76ef6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentPrototypeTest_ProtoWalkBackground_Test>>(
                    TestFactoryImpl::<ConcurrentPrototypeTest_ProtoWalkBackground_Test>::internal_new_d5f79(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentPrototypeTest_ProtoWalkBackground_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Test to search on a background thread, while the main thread modifies the
/// descriptor array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test),
    pub delete: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test),
    pub SetUp: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test),
    pub TearDown: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test),
    pub TestBody: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_vtable {
        destroy: ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test to search on a background thread, while the main thread modifies the
        // descriptor array.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_JSObject::new();
        let _handles = rt::guard(&raw mut handles);
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let js_object = Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let name = DirectHandle::<String_>::internal_new_T_674_f08ef(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"property".as_ptr(),
        ));
        let value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::MakeString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"dummy_value".as_ptr(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::DefinePropertyOrElementIgnoreAttributes(
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            NONE,
        )
        .Check();
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut handles,
                PersistentHandles::NewHandle_44::<JSObject>(ph.op_arrow(), js_object),
            );
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        // Pass persistent handles to background thread.
        let mut thread: __Cr_unique_ptr_ConcurrentSearchThread_7765e = {
            rt::temp!(t_2, vector_Handle_JSObject);
            let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
            ConcurrentSearchThread::ctor(
                p_1,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                {
                    *t_2.p() = vector_Handle_JSObject::__Cr_new_T_8c437(&raw mut handles);
                    t_2.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
            );
            __Cr_unique_ptr_ConcurrentSearchThread_7765e::new_165(p_1)
        };
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(sema_started);
        // Exercise descriptor array.
        for i in 0..20i32 {
            let filler_name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"filler_property_".as_ptr(),
                i,
            );
            let filler_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"dummy_value".as_ptr(),
            ));
            JSObject::DefinePropertyOrElementIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_object),
                DirectHandle::<Name>::new_T_669::<String_>(filler_name),
                filler_value,
                NONE,
            )
            .Check();
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_test_info_() {
    *ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de05);
        string::ctor_0(t_1.p(), c"ConcurrentPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProtoWalkBackground_DescriptorArrayWrite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_de05::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test>,
                >(TestFactoryImpl::<
                    ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test,
                >::internal_new_151ce());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentPrototypeTest_ProtoWalkBackground_DescriptorArrayWrite_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test),
    pub delete: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test),
    pub SetUp: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test),
    pub TearDown: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test),
    pub TestBody: unsafe fn(*mut ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_vtable {
        destroy: ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_JSObject::new();
        let _handles = rt::guard(&raw mut handles);
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let js_object = Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        for _ in 0..kNumHandles {
            vector_Handle_JSObject::__Cr_push_back_T_780bf(
                &raw mut handles,
                PersistentHandles::NewHandle_44::<JSObject>(ph.op_arrow(), js_object),
            );
        }
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        // Pass persistent handles to background thread.
        let mut thread: __Cr_unique_ptr_ConcurrentSearchThread_7765e = {
            rt::temp!(t_2, vector_Handle_JSObject);
            let p_1 = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
            ConcurrentSearchThread::ctor(
                p_1,
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                {
                    *t_2.p() = vector_Handle_JSObject::__Cr_new_T_8c437(&raw mut handles);
                    t_2.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                sema_started,
            );
            __Cr_unique_ptr_ConcurrentSearchThread_7765e::new_165(p_1)
        };
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        // The prototype chain looks like this JSObject -> Object -> null. Change the
        // prototype of the js_object to be JSObject -> null, and then back a bunch of
        // times.
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(js_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut old_proto = Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
            Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let mut new_proto = Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
            Map::prototype(HeapObject::map(old_proto.internal_op_arrow_const_3ce6b().op_arrow()).op_arrow()).base,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        Semaphore::Wait(sema_started);
        for i in 0..20i32 {
            rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut JSReceiver::SetPrototype(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(js_object), DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapObject>(*if i % 2 == 0 { &raw mut new_proto } else { &raw mut old_proto }), false, kDontThrow)), V8_Fatal, c"JSReceiver::SetPrototype(i_isolate(), js_object, i % 2 == 0 ? new_proto : old_proto, false, kDontThrow) .FromJust()");
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_test_info_() {
    *ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b10b);
        string::ctor_0(t_1.p(), c"ConcurrentPrototypeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProtoWalkBackground_PrototypeChainWrite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-prototype-unittest.cc".as_ptr(),
                152,
            ),
            unique_ptr_b10b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test>,
                >(TestFactoryImpl::<
                    ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test,
                >::internal_new_b7d9a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentPrototypeTest_ProtoWalkBackground_PrototypeChainWrite_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
