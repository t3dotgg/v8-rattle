// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-js-array-unittest.cc

use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    Delete, UniquePtrConcurrentJsArrayTestArrayWithCowElementsTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorJSArray;
use crate::src::api::api::Utils;
use crate::src::base::logging::check_eq;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{RELAXED_LOAD, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::is_smi_or_object_elements_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::lookup::ConcurrentLookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedReadOnly};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_map;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub const NUM_ARRAYS: i32 = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub handles: VectorJSArray,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sema_started: *mut Semaphore,
}

impl BackgroundThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BackgroundThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).ph);
        VectorJSArray::destroy(&raw mut (*this).handles);
        Thread::destroy(this as *mut Thread);
    }
}

rt::forward!(BackgroundThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BackgroundThread {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut VectorJSArray,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        sema_started: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = rt::table!(BACKGROUND_THREAD_VTABLE);
        (*this).heap = heap;
        (*this).handles = VectorJSArray::new_move(handles);
        (*this).ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut ph);
        (*this).sema_started = sema_started;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        let isolate = Heap::isolate((*this).heap);
        for i in 0..NUM_ARRAYS {
            *VectorJSArray::index_mut(&raw mut (*this).handles, i as usize) =
                LocalHeap::new_persistent_handle_object::<JSArray>(
                    local_heap,
                    *VectorJSArray::index_mut(&raw mut (*this).handles, i as usize),
                );
        }
        Semaphore::signal((*this).sema_started);
        // Iterate in the opposite directions as the main thread to make a race at
        // some point more likely.
        for i in 0..NUM_ARRAYS {
            let x =
                DirectHandle::<JSArray>::from_handle(*VectorJSArray::index_mut(&raw mut (*this).handles, i as usize));
            let elements = DirectHandle::<FixedArrayBase>::from_handle(LocalHeap::new_persistent_handle::<
                Tagged<FixedArrayBase>,
                FixedArrayBase,
            >(
                local_heap,
                JSObject::elements_with_relaxed_load_tag(x.arrow().arrow().arrow() as *const JSObject, RELAXED_LOAD),
            ));
            let elements_kind =
                Map::elements_kind(HeapObject::map(x.arrow().arrow().arrow() as *const HeapObject).arrow());
            // Mirroring the conditions in JSArrayRef::get_own_cow_element.
            if !is_smi_or_object_elements_kind(elements_kind) {
                continue;
            }
            if HeapObject::map(elements.arrow().arrow().arrow() as *const HeapObject)
                .base
                .base
                .ne(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map().base.base.base)
            {
                continue;
            }
            let mut result = ConcurrentLookupIterator::try_get_own_cow_element(
                isolate,
                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(elements.deref()),
                elements_kind,
                Smi::to_int(JSArray::length_with_relaxed_load_tag(x.arrow().arrow().arrow(), RELAXED_LOAD).base),
                RUN_INDEX as usize,
            );
            if result.base.base.base.base.base.has_value() {
                // On any success, the elements at index 1 must be the original value
                // Tagged<Smi>(1).
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_smi_object(
                                *optional::<TaggedObject>::value_mut(&raw mut result)
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/objects/concurrent-js-array-unittest.cc"),
                                76,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSmi(result.value())".as_ptr(),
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
                check_eq!(
                    Smi::to_int(*optional::<TaggedObject>::value_mut(&raw mut result)),
                    1,
                    c"Smi::ToInt(result.value()) == 1"
                );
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
    type_info: std::ptr::null(),
    slots: BackgroundThreadVtable {
        destroy: BackgroundThread::destroy,
        delete: |p0| unsafe {
            BackgroundThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: BackgroundThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentJsArrayTestArrayWithCowElementsTest {
    pub base: TestWithContext,
}

impl ConcurrentJsArrayTestArrayWithCowElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = Isolate::new_persistent_handles(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::scoped!(VectorJSArray, handles = VectorJSArray::new());
        rt::scoped!(VectorJSArray, persistent_handles = VectorJSArray::new());
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        // Create NUM_ARRAYS arrays with COW backing stores.
        TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"function f() { return [0,1,2,3,4]; }\nconst xs = [];\nlet i = 0;\n".as_ptr(),
        );
        for _ in 0..NUM_ARRAYS {
            let x = cast::<Handle<Object>, Handle<JSArray>, JSArray, Object>(Utils::open_handle_data(
                Local::<Value>::deref(&TestWithIsolate::run_js(
                    this as *mut TestWithIsolate,
                    c"xs[i++] = f();".as_ptr(),
                )) as *const Data,
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Tagged<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
                    &raw mut gtest_ar,
                    c"x->elements()->map()".as_ptr(),
                    c"ReadOnlyRoots(i_isolate()).fixed_cow_array_map()".as_ptr(),
                    &HeapObject::map(
                        JSObject::elements(x.arrow().arrow() as *const JSObject).arrow() as *const HeapObject
                    ),
                    &ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        .fixed_cow_array_map(),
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
                            c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                            106,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            VectorJSArray::push_back_copy(&raw mut handles, x);
            VectorJSArray::push_back_move(
                &raw mut persistent_handles,
                PersistentHandles::new_handle_handle::<JSArray>(ph.arrow(), x),
            );
        }
        rt::object!(sema_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        rt::scoped!(unique_ptr<BackgroundThread, default_delete<BackgroundThread>>, thread = {
            rt::temp!(t, VectorJSArray);
            let p = rt::operator_new(size_of::<BackgroundThread>()) as *mut BackgroundThread;
            BackgroundThread::construct(p, Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)), {
                *t.p() = VectorJSArray::new_copy(&raw const persistent_handles);
                t.live()
            }, unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut ph), sema_started);
            unique_ptr::<BackgroundThread, default_delete<BackgroundThread>>::with_p(p)
        });
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/concurrent-js-array-unittest.cc"),
                        116,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::wait(sema_started);
        // On the main thread, mutate the arrays, converting to a non-COW backing
        // store.
        let mut i = NUM_ARRAYS - 1;
        while i >= 0 {
            TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                *(TEST_BODY_MUTATORS.p() as *const *const i8).offset((i % NUM_MUTATORS) as isize),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_map(
                    &raw mut gtest_ar,
                    c"handles[i]->elements()->map()".as_ptr(),
                    c"ReadOnlyRoots(i_isolate()).fixed_cow_array_map()".as_ptr(),
                    &HeapObject::map(
                        JSObject::elements((*VectorJSArray::index_mut(&raw mut handles, i as usize)).arrow().arrow()
                            as *const JSObject)
                        .arrow() as *const HeapObject,
                    ),
                    &ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                        .fixed_cow_array_map(),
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
                            c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(),
                            132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i -= 1;
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConcurrentJsArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ArrayWithCowElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 89)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(), 89), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-js-array-unittest.cc".as_ptr(), 89), UniquePtrConcurrentJsArrayTestArrayWithCowElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConcurrentJsArrayTestArrayWithCowElementsTest>, UniquePtrConcurrentJsArrayTestArrayWithCowElementsTest>(TestFactoryImpl::<ConcurrentJsArrayTestArrayWithCowElementsTest>::new_concurrent_js_array_test_array_with_cow_elements_test())).0) as *mut TestFactoryBase)
    };
}

/// On the main thread, mutate the arrays, converting to a non-COW backing
/// store.
pub static TEST_BODY_MUTATORS: rt::Const<[*const i8; 9]> = rt::Const::new([
    c"xs[--i].length--;".as_ptr(),
    c"xs[--i].length++;".as_ptr(),
    c"xs[--i].length = 0;".as_ptr(),
    c"xs[--i][1] = 42;".as_ptr(),
    c"delete xs[--i][1];".as_ptr(),
    c"xs[--i].push(42);".as_ptr(),
    c"xs[--i].pop();".as_ptr(),
    c"xs[--i][1] = 1.5;".as_ptr(),
    c"xs[--i][1] = {};".as_ptr(),
]);

pub const NUM_MUTATORS: i32 = rt::len(TEST_BODY_MUTATORS.p()) as i32;

impl ConcurrentJsArrayTestArrayWithCowElementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_JS_ARRAY_TEST_ARRAY_WITH_COW_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ConcurrentJsArrayTestArrayWithCowElementsTestVtable {
        destroy: ConcurrentJsArrayTestArrayWithCowElementsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentJsArrayTestArrayWithCowElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentJsArrayTestArrayWithCowElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
