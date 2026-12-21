// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-js-array-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrConcurrentJsArrayTestArrayWithCowElementsTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorJSArray;
use crate::src::api::api::Utils;
use crate::src::base::logging::check_eq;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{RELAXED_LOAD, ThreadKind};
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::is_smi_or_object_elements_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::lookup::ConcurrentLookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedReadOnly};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_map;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const NUM_ARRAYS: i32 = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub handles: VectorJSArray,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sema_started: Ptr<Semaphore>,
}

rt::derives!(BackgroundThread, base: Thread);

impl BackgroundThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BackgroundThreadVtable>>()).delete)(self.p().raw()) }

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
        handles: Ptr<VectorJSArray>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        sema_started: Ptr<Semaphore>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().handles = VectorJSArray::new_move(handles);
        self.m().ph = unique_ptr::new_move(ph.p());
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
        let isolate = self.heap.isolate();
        for i in 0..NUM_ARRAYS {
            *self.handles.index_mut(i as usize).m() =
                local_heap.new_persistent_handle_object(*self.handles.index_mut(i as usize));
        }
        self.sema_started.signal();
        // Iterate in the opposite directions as the main thread to make a race at
        // some point more likely.
        for i in 0..NUM_ARRAYS {
            let x = <DirectHandle<JSArray>>::from_handle(*self.handles.index_mut(i as usize));
            let elements = <DirectHandle<FixedArrayBase>>::from_handle(
                local_heap.new_persistent_handle::<FixedArrayBase, _, Handle_2<FixedArrayBase>>(
                    x.elements_with_relaxed_load_tag(RELAXED_LOAD),
                ),
            );
            let elements_kind = x.map().elements_kind();
            // Mirroring the conditions in JSArrayRef::get_own_cow_element.
            if !is_smi_or_object_elements_kind(elements_kind) {
                continue;
            }
            if elements.map().base.base.ne(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map().base.base.base) {
                continue;
            }
            let result = ConcurrentLookupIterator::try_get_own_cow_element(
                isolate,
                cast::<FixedArray, FixedArrayBase, _, _>(elements.deref()),
                elements_kind,
                Smi::to_int(x.length_with_relaxed_load_tag(RELAXED_LOAD).base),
                RUN_INDEX as usize,
            );
            if result.base.has_value() {
                // On any success, the elements at index 1 must be the original value
                // Tagged<Smi>(1).
                expect_true!(
                    is_smi_object(*result.value_mut()),
                    c"../../test/unittests/objects/concurrent-js-array-unittest.cc",
                    c"IsSmi(result.value())",
                    76
                );
                check_eq!(Smi::to_int(*result.value_mut()), 1, c"Smi::ToInt(result.value()) == 1");
            }
        }
    }
}

/// Iterate in the opposite directions as the main thread to make a race at
/// some point more likely.
pub const RUN_INDEX: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadVtable {
    pub destroy: unsafe fn(*mut BackgroundThread),
    pub delete: unsafe fn(*mut BackgroundThread),
    pub run: unsafe fn(*mut BackgroundThread),
    pub notify_started_and_dispatch: unsafe fn(*mut BackgroundThread),
    pub dispatch: unsafe fn(*mut BackgroundThread),
}

pub static BACKGROUND_THREAD_VTABLE: rt::Const<(rt::VTable<BackgroundThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundThreadVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentJsArrayTestArrayWithCowElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentJsArrayTestArrayWithCowElementsTest, base: TestWithContext);

impl ConcurrentJsArrayTestArrayWithCowElementsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        rt::scoped!(VectorJSArray, handles = VectorJSArray::new());
        rt::scoped!(VectorJSArray, persistent_handles = VectorJSArray::new());
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // Create NUM_ARRAYS arrays with COW backing stores.
        TestWithIsolate::run_js(self, c"function f() { return [0,1,2,3,4]; }\nconst xs = [];\nlet i = 0;\n".p());
        for _ in 0..NUM_ARRAYS {
            let x = cast::<JSArray, Object, _, Handle_2<JSArray>>(Utils::open_handle_data(
                TestWithIsolate::run_js(self, c"xs[i++] = f();".p()).deref().cast(),
            ));
            expect_eq!(
                Ptr::to(&mut x.elements().map()),
                Ptr::to(&mut ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).fixed_cow_array_map()),
                Tagged<Map>,
                TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>,
                c"x->elements()->map()",
                c"ReadOnlyRoots(i_isolate()).fixed_cow_array_map()",
                c"../../test/unittests/objects/concurrent-js-array-unittest.cc",
                106
            );
            handles.push_back_copy(x);
            persistent_handles.push_back_move(ph.new_handle_handle(x));
        }
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<BackgroundThread, default_delete<BackgroundThread>>, thread = {
            let p = rt::operator_new(size_of::<BackgroundThread>()).cast::<BackgroundThread>();
            let a = TestWithIsolate::i_isolate(self).heap_mut();
            rt::scoped!(VectorJSArray, t = VectorJSArray::new_copy(persistent_handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), sema_started);
            unique_ptr::<BackgroundThread, default_delete<BackgroundThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-js-array-unittest.cc",
            c"thread->Start()",
            116
        );
        sema_started.wait();
        // On the main thread, mutate the arrays, converting to a non-COW backing
        // store.
        let mut i = NUM_ARRAYS - 1;
        while i >= 0 {
            {
                TestWithIsolate::run_js(
                    self,
                    *TEST_BODY_MUTATORS.p().cast::<Ptr<i8>>().offset((i % NUM_MUTATORS) as isize),
                );
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_map(c"handles[i]->elements()->map()".p(), c"ReadOnlyRoots(i_isolate()).fixed_cow_array_map()".p(), Ptr::to(&mut handles.index_mut(i as usize).elements().map()), Ptr::to(&mut ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).fixed_cow_array_map())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/concurrent-js-array-unittest.cc".p(),
                            132,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i -= 1;
        }
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentJsArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayWithCowElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-js-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-js-array-unittest.cc".p(), 89), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-js-array-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentJsArrayTestArrayWithCowElementsTest>(TestFactoryImpl::<ConcurrentJsArrayTestArrayWithCowElementsTest>::new_concurrent_js_array_test_array_with_cow_elements_test())).0).release().cast())
    };
}

/// On the main thread, mutate the arrays, converting to a non-COW backing
/// store.
pub static TEST_BODY_MUTATORS: rt::Const<[Ptr<i8>; 9]> = rt::Const::new([
    Ptr::new(c"xs[--i].length--;".as_ptr()),
    Ptr::new(c"xs[--i].length++;".as_ptr()),
    Ptr::new(c"xs[--i].length = 0;".as_ptr()),
    Ptr::new(c"xs[--i][1] = 42;".as_ptr()),
    Ptr::new(c"delete xs[--i][1];".as_ptr()),
    Ptr::new(c"xs[--i].push(42);".as_ptr()),
    Ptr::new(c"xs[--i].pop();".as_ptr()),
    Ptr::new(c"xs[--i][1] = 1.5;".as_ptr()),
    Ptr::new(c"xs[--i][1] = {};".as_ptr()),
]);

pub const NUM_MUTATORS: i32 = rt::len(TEST_BODY_MUTATORS.p()) as i32;

impl ConcurrentJsArrayTestArrayWithCowElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_JS_ARRAY_TEST_ARRAY_WITH_COW_ELEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentJsArrayTestArrayWithCowElementsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentJsArrayTestArrayWithCowElementsTest),
    pub delete: unsafe fn(*mut ConcurrentJsArrayTestArrayWithCowElementsTest),
    pub set_up: unsafe fn(*mut ConcurrentJsArrayTestArrayWithCowElementsTest),
    pub tear_down: unsafe fn(*mut ConcurrentJsArrayTestArrayWithCowElementsTest),
    pub test_body: unsafe fn(*mut ConcurrentJsArrayTestArrayWithCowElementsTest),
    pub setup: unsafe fn(*mut ConcurrentJsArrayTestArrayWithCowElementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_JS_ARRAY_TEST_ARRAY_WITH_COW_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentJsArrayTestArrayWithCowElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentJsArrayTestArrayWithCowElementsTestVtable {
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
