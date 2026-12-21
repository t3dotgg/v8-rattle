// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-descriptor-array-unittest.cc

use std::ptr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest,
    UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorJSObjectHandle;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, NewJSObjectType, ThreadKind};
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, is_unique_name_name};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_gt, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub handles: VectorJSObjectHandle,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub name: Handle_2<Name>,
    pub sema_started: Ptr<Semaphore>,
}

rt::derives!(ConcurrentSearchThread, base: Thread);

impl ConcurrentSearchThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentSearchThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ph.destroy::<(), (), (), ()>();
        self.handles.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        handles: Ptr<VectorJSObjectHandle>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        name: Handle_2<Name>,
        sema_started: Ptr<Semaphore>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_SEARCH_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().handles = VectorJSObjectHandle::new_move(handles);
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().name = name;
        self.m().sema_started = sema_started;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::new_move(self.ph.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        for _ in 0..NUM_HANDLES {
            self.handles.push_back_move(local_heap.new_persistent_handle_object(*self.handles.index_mut(0)));
        }
        self.sema_started.signal();
        let begin = self.handles.begin_mut();
        let end = self.handles.end_mut();
        while !eq_wrap_iter(begin, end) {
            {
                let handle = <DirectHandle<JSObject>>::from_handle(*begin.deref());
                // Lookup the named property on the {map}.
                expect_true!(
                    is_unique_name_name(self.name.deref()),
                    c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
                    c"IsUniqueName(*name_)",
                    53
                );
                let map = <DirectHandle<Map>>::with_object_and_local_heap(handle.map(), local_heap);
                let descriptors = <DirectHandle<DescriptorArray>>::with_object_and_local_heap(
                    map.instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD),
                    local_heap,
                );
                let is_background_thread = true;
                let number = descriptors.search_map(self.name.deref(), map.deref(), is_background_thread);
                expect_true_2!(
                    number.is_found(),
                    c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
                    c"number.is_found()",
                    61
                );
            }
            begin.inc();
        }
        expect_eq_2!(
            Ptr::to(&mut (self.handles.size() as i32)),
            Ptr::to(&mut (NUM_HANDLES * 2)),
            i32,
            i32,
            c"static_cast<int>(handles_.size())",
            c"kNumHandles * 2",
            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
            64
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchThread),
    pub delete: unsafe fn(*mut ConcurrentSearchThread),
    pub run: unsafe fn(*mut ConcurrentSearchThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentSearchThread),
    pub dispatch: unsafe fn(*mut ConcurrentSearchThread),
}

pub static CONCURRENT_SEARCH_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentSearchThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentSearchThreadVtable {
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

/// Uses linear search on a flat object, with up to 8 elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest, base: TestWithContext);

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        rt::scoped!(VectorJSObjectHandle, handles = VectorJSObjectHandle::new());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let js_object =
            factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
        let name = TestWithIsolate::make_string(self, c"property".p());
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"dummy_value".p(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_handle(js_object),
            DirectHandle::from_handle_string(name),
            value,
            NONE,
        )
        .check();
        for _ in 0..NUM_HANDLES {
            handles.push_back_move(ph.new_handle_handle(js_object));
        }
        let persistent_name = Handle_2::<Name>::from_handle(ph.new_handle_handle(name));
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
            let a = TestWithIsolate::i_isolate(self).heap_mut();
            rt::scoped!(VectorJSObjectHandle, t = VectorJSObjectHandle::new_move(handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), persistent_name, sema_started);
            unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
            c"thread->Start()",
            106
        );
        sema_started.wait();
        // Exercise descriptor in main thread too.
        for i in 0..7i32 {
            let filler_name = TestWithIsolate::make_name(self, c"filler_property_".p(), i);
            let filler_value = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                TestWithIsolate::make_string(self, c"dummy_value".p()),
            );
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::from_handle(js_object),
                DirectHandle::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        expect_eq!(
            Ptr::to(&mut js_object.map().number_of_own_descriptors()),
            Ptr::to(&mut 8),
            i32,
            i32,
            c"js_object->map()->NumberOfOwnDescriptors()",
            c"8",
            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
            118
        );
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentDescriptorArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"LinearSearchFlatObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".p(), 76), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectTest>(TestFactoryImpl::<ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest>::new_concurrent_descriptor_array_test_linear_search_flat_object_test())).0).release().cast())
    };
}

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_TEST_VTABLE));
        // Uses linear search on a flat object, with up to 8 elements.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub delete: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub set_up: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub tear_down: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub test_body: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest),
    pub setup:
        unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentDescriptorArrayTestLinearSearchFlatObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentDescriptorArrayTestLinearSearchFlatObjectTestVtable {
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

/// Uses linear search on a flat object, which has more than 8 elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest, base: TestWithContext);

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        rt::scoped!(VectorJSObjectHandle, handles = VectorJSObjectHandle::new());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let function = <DirectHandle<JSFunction>>::from_handle(
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string())),
        );
        let js_object =
            factory.new_js_object(function, AllocationType::Young, NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper);
        let name = TestWithIsolate::make_string(self, c"property".p());
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_string(TestWithIsolate::make_string(
            self,
            c"dummy_value".p(),
        ));
        // For the default constructor function no in-object properties are reserved
        // hence adding a single property will initialize the property-array.
        JSObject::define_property_or_element_ignore_attributes(
            DirectHandle::from_handle(js_object),
            DirectHandle::from_handle_string(name),
            value,
            NONE,
        )
        .check();
        // If we have more than 8 properties we would do a binary search. However,
        // since we are going search in a background thread, we force a linear search
        // that is safe to do in the background.
        for i in 0..10i32 {
            let filler_name = TestWithIsolate::make_name(self, c"filler_property_".p(), i);
            let filler_value = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                TestWithIsolate::make_string(self, c"dummy_value".p()),
            );
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::from_handle(js_object),
                DirectHandle::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        expect_gt!(
            Ptr::to(&mut js_object.map().number_of_own_descriptors()),
            Ptr::to(&mut 8),
            c"js_object->map()->NumberOfOwnDescriptors()",
            c"8",
            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
            152
        );
        for _ in 0..NUM_HANDLES {
            handles.push_back_move(ph.new_handle_handle(js_object));
        }
        let persistent_name = Handle_2::<Name>::from_handle(ph.new_handle_handle(name));
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
            let a = TestWithIsolate::i_isolate(self).heap_mut();
            rt::scoped!(VectorJSObjectHandle, t = VectorJSObjectHandle::new_move(handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), persistent_name, sema_started);
            unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc",
            c"thread->Start()",
            166
        );
        sema_started.wait();
        // Exercise descriptor in main thread too.
        for i in 10..20i32 {
            let filler_name = TestWithIsolate::make_name(self, c"filler_property_".p(), i);
            let filler_value = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                TestWithIsolate::make_string(self, c"dummy_value".p()),
            );
            JSObject::define_property_or_element_ignore_attributes(
                DirectHandle::from_handle(js_object),
                DirectHandle::from_direct_handle(filler_name),
                filler_value,
                NONE,
            )
            .check();
        }
        thread.join();
    }
}

pub static CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_descriptor_array_test_linear_search_flat_object_many_elements_test_test_info() {
    *CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentDescriptorArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"LinearSearchFlatObject_ManyElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 124)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".p(), 124), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-descriptor-array-unittest.cc".p(), 124), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest>(TestFactoryImpl::<ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest>::new_concurrent_descriptor_array_test_linear_search_flat_object_many_elements_test())).0).release().cast())
    };
}

impl ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_VTABLE));
        // Uses linear search on a flat object, which has more than 8 elements.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub delete: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub set_up: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub tear_down: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub test_body: unsafe fn(*mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest),
    pub setup: unsafe fn(
        *mut ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_DESCRIPTOR_ARRAY_TEST_LINEAR_SEARCH_FLAT_OBJECT_MANY_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentDescriptorArrayTestLinearSearchFlatObjectManyElementsTestVtable {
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
