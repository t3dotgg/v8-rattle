// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/execution/microtask-queue-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_microtask_queue;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_internal::{MICROTASK_CALLBACK_DATA_TAG, MICROTASK_CALLBACK_TAG};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_promise::{Promise, PromiseHookType};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::functional::{ConstructFuzzOneClosure, __policy_func, __policy_storage, function_6};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::tuple::make_tuple_with_2_args;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_not_null, check_null};
use crate::src::common::globals::AllocationType;
use crate::src::execution::microtask_queue::{MINIMUM_CAPACITY, MicrotaskQueue};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::objects::contexts;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{is_promise_fulfill_reaction_job_task, is_promise_reject_reaction_job_task};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_false_object, is_true_object};
use crate::src::objects::promise::{PromiseFulfillReactionJobTask, PromiseRejectReactionJobTask};
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_232_VALUE, SOURCE_LOCATION_IMPL_44_VALUE, SOURCE_LOCATION_IMPL_7_VALUE,
};
use crate::test_::unittests::copies::lib::tuple::TupleMicrotaskQueueTestConfig;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_isize_isize, cmp_helper_lt_isize_i32, cmp_helper_lt_isize_isize,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithIsolate, TestWithPlatform, WithContextMixin, WithInternalIsolateMixin, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface,
    WithParamInterfaceVtable, assert_eq, assert_true, cmp_helper_ne_ptr_ptr, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_4_args;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple4, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, ValueArray, test_not_empty,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn get_raw(ptr: Ptr<BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>>) -> Ptr<MicrotaskQueue> {
    ptr.get()
}

pub unsafe fn run_std_function(data: Ptr<rt::c_void>) {
    rt::scoped!(unique_ptr<function_6, default_delete<function_6>>, f = unique_ptr::<function_6, default_delete<function_6>>::with_ptr(data.cast()));
    f.deref().call();
}

pub unsafe fn run_std_function_plain(p0: *mut rt::c_void) { run_std_function(Ptr::new(p0)) }

pub unsafe fn run_std_function_with_data(data: Local<Data>) {
    let ext = data.as_external();
    rt::scoped!(unique_ptr<function_6, default_delete<function_6>>, f = unique_ptr::<function_6, default_delete<function_6>>::with_ptr(ext.value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT).cast()));
    f.deref().call();
}

pub unsafe fn run_std_function_with_data_plain(p0: usize) { run_std_function_with_data(rt::same_bytes(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithFinalizationRegistryMixin {
    pub base: TestWithIsolate,
}

rt::derives!(WithFinalizationRegistryMixin, base: TestWithIsolate);

impl WithFinalizationRegistryMixin {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()).cast::<SaveFlags>();
        p.construct();
        *SAVE_FLAGS.p().m() = p;
        V8_FLAGS.expose_gc.set(true);
        V8_FLAGS.allow_natives_syntax.set(true);
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        check_not_null!(*SAVE_FLAGS.p(), c"(save_flags_) != nullptr");
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        *SAVE_FLAGS.p().m() = Ptr::null();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithFinalizationRegistryMixinVtable {
    pub destroy: unsafe fn(*mut WithFinalizationRegistryMixin),
    pub delete: unsafe fn(*mut WithFinalizationRegistryMixin),
    pub set_up: unsafe fn(*mut WithFinalizationRegistryMixin),
    pub tear_down: unsafe fn(*mut WithFinalizationRegistryMixin),
    pub test_body: unsafe fn(*mut WithFinalizationRegistryMixin),
    pub setup: unsafe fn(*mut WithFinalizationRegistryMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE: rt::Const<(rt::VTable<WithFinalizationRegistryMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithFinalizationRegistryMixinVtable {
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

pub static SAVE_FLAGS: rt::Global<Ptr<SaveFlags>> = rt::Global::new(Ptr::null());

pub unsafe fn dummy_promise_hook_plain(p0: i32, p1: usize, p2: usize) {
    dummy_promise_hook(PromiseHookType::from_raw(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn dummy_promise_hook(type_: PromiseHookType, promise: Local<Promise>, parent: Local<Value>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestConfig {
    pub runtime_promise_hook: bool,
    pub callback_v8_data: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTest {
    pub base_with_internal_isolate_mixin: WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin>>,
    pub base_with_param_interface: WithParamInterface<MicrotaskQueueTestConfig>,
    pub microtask_queue: BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>,
}

rt::derives!(MicrotaskQueueTest, base_with_internal_isolate_mixin: WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin>>);

impl MicrotaskQueueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<WithContextMixin<WithFinalizationRegistryMixin>>::construct_test_with_isolate_with_finalization_registry_mixin(self);
        *rt::base_after!(
            self.p(),
            WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin>>,
            WithParamInterface<MicrotaskQueueTestConfig>
        )
        .m() = WithParamInterface::<MicrotaskQueueTestConfig>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_VTABLE, 1));
        self.m().microtask_queue =
            BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_232_VALUE.p(),
            }));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_VTABLE, 1));
        self.microtask_queue.destroy();
        rt::base_after!(
            self.p(),
            WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin>>,
            WithParamInterface<MicrotaskQueueTestConfig>
        )
        .destroy();
        WithInternalIsolateMixin::<WithContextMixin<WithFinalizationRegistryMixin>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_microtask(
        &self,
        f: Ptr<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>,
    ) -> DirectHandle<Microtask> {
        let closure = rt::operator_new(size_of::<function_6>()).cast::<function_6>();
        closure.construct(*f);
        let runner = <DirectHandle<Foreign>>::from_handle(self.factory().new_foreign::<{ MICROTASK_CALLBACK_TAG }>(
            if WithParamInterface::<MicrotaskQueueTestConfig>::get_param().callback_v8_data {
                rt::fn_address(run_std_function_with_data_plain as unsafe fn(usize))
            } else {
                rt::fn_address(run_std_function_plain as unsafe fn(*mut rt::c_void))
            },
            AllocationType::Young,
        ));
        let data: DirectHandle<Object, Handle<Object>> = if WithParamInterface::<MicrotaskQueueTestConfig>::get_param()
            .callback_v8_data
        {
            let ext_data = External::make(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                closure.cast(),
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            );
            Utils::open_direct_handle_external(ext_data.deref())
        } else {
            DirectHandle::<Object, Handle<Object>>::from_handle_foreign(
                self.factory()
                    .new_foreign::<{ MICROTASK_CALLBACK_DATA_TAG }>(closure.raw() as usize, AllocationType::Young),
            )
        };
        <DirectHandle<Microtask>>::from_direct_handle_callback_task(self.factory().new_callback_task(runner, data))
    }

    #[inline]
    pub unsafe fn enqueue<F: Copy>(&self, f: Ptr<F>)
    where
        __policy_func<unsafe fn(*const __policy_storage)>: ConstructFuzzOneClosure<F>,
    {
        let closure = rt::operator_new(size_of::<function_6>()).cast::<function_6>();
        closure.construct(*f);
        if WithParamInterface::<MicrotaskQueueTestConfig>::get_param().callback_v8_data {
            let data = External::make(self.v8_isolate(), closure.cast(), EXTERNAL_POINTER_TYPE_TAG_DEFAULT);
            self.microtask_queue().enqueue_microtask_isolate_fn_data(
                self.v8_isolate(),
                Some(run_std_function_with_data_plain),
                Local::from_local_external(data),
            );
        } else {
            self.microtask_queue().enqueue_microtask_isolate_fn(
                self.v8_isolate(),
                Some(run_std_function_plain),
                closure.cast(),
            );
        }
    }

    #[inline]
    pub unsafe fn name_from_chars<const N: usize>(&self, chars: Ptr<[i8; N]>) -> DirectHandle<Name> {
        DirectHandle::from_handle_string(
            self.isolate().factory().new_string_from_static_chars(chars, AllocationType::Young),
        )
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        self.microtask_queue.assign_2(MicrotaskQueue::make(self.isolate()));
        self.native_context()
            .set_microtask_queue(IsolateForPointerCompression::new(self.isolate()), self.microtask_queue());
        if WithParamInterface::<MicrotaskQueueTestConfig>::get_param().runtime_promise_hook {
            // Use a PromiseHook to switch the implementation to resolve_promise
            // runtime, instead of resolve_promise builtin.
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .set_promise_hook(Some(dummy_promise_hook_plain));
        }
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        if !self.microtask_queue().is_null() {
            self.microtask_queue().run_microtasks(self.isolate());
            self.context().detach_global();
        }
    }

    #[inline]
    pub unsafe fn microtask_queue(&self) -> Ptr<MicrotaskQueue> { get_raw(self.microtask_queue.p()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTest, base_with_param_interface))
                    .cast::<MicrotaskQueueTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTest, base_with_param_interface))
                    .cast::<MicrotaskQueueTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor {
    pub base: RootVisitor,
    pub visited: vector<TaggedObject, allocator<TaggedObject>>,
}

rt::derives!(RecordingVisitor, base: RootVisitor);

impl RecordingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), visited: vector::new() };
        this.vptr = Ptr::new(rt::table!(RECORDING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RECORDING_VISITOR_VTABLE));
        self.visited.destroy();
        RootVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let current = start;
        while current.ne(end.base) {
            self.visited.push_back_move(current.deref());
            current.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn visited(&self) -> Ptr<vector<TaggedObject, allocator<TaggedObject>>> { self.visited.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitorVtable {
    pub destroy: unsafe fn(*mut RecordingVisitor),
    pub delete: unsafe fn(*mut RecordingVisitor),
    pub visit_root_pointers: unsafe fn(*mut RecordingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RecordingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RecordingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RecordingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut RecordingVisitor, u32),
    pub collector: unsafe fn(*const RecordingVisitor) -> i32,
}

impl rt::Destroy for RecordingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordingVisitor) { RecordingVisitor::destroy(&*this) }
}

pub static RECORDING_VISITOR_VTABLE: rt::Const<(rt::VTable<RecordingVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RecordingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
    },
},));

/// Sanity check. Ensure a microtask is stored in a queue and run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestEnqueueAndRunTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestEnqueueAndRunTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestEnqueueAndRunTest {
    pub unsafe fn test_body(&self) {
        let mut ran = false;
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().capacity()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->capacity()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            194
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            195
        );
        self.enqueue::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(Ptr::to(
            &mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure { this_: self.p(), ran: ran.p() },
        ));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"MicrotaskQueue::kMinimumCapacity".p(), c"microtask_queue()->capacity()".p(), *MINIMUM_CAPACITY.p(), self.microtask_queue().capacity()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        201,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"1",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            202
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().run_microtasks(self.isolate())),
            i32,
            i32,
            c"1",
            c"microtask_queue()->RunMicrotasks(isolate())",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            203
        );
        expect_true!(ran, c"../../test/unittests/execution/microtask-queue-unittest.cc", c"ran", 204);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            205
        );
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = MicrotaskQueueTestEnqueueAndRunTest::add_to_registry();
}

impl MicrotaskQueueTestEnqueueAndRunTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure {
    pub this_: Ptr<MicrotaskQueueTestEnqueueAndRunTest>,
    pub ran: Ptr<bool>,
}

impl MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        expect_false!(*self.ran, c"../../test/unittests/execution/microtask-queue-unittest.cc", c"ran", 197);
        *self.ran.m() = true;
        expect_true_2!(
            self.this_.microtask_queue().has_microtasks_suppressions(),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"microtask_queue()->HasMicrotasksSuppressions()",
            199
        );
    }
}

impl MicrotaskQueueTestEnqueueAndRunTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Sanity check. Ensure a microtask is stored in a queue and run.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        192,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"EnqueueAndRun".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        192,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE, 1));
        // Sanity check. Ensure a microtask is stored in a queue and run.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestEnqueueAndRunTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestEnqueueAndRunTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestEnqueueAndRunTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestEnqueueAndRunTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestEnqueueAndRunTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestEnqueueAndRunTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestEnqueueAndRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestEnqueueAndRunTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestEnqueueAndRunTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestEnqueueAndRunTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestEnqueueAndRunTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

/// The public v8::MicrotaskQueue policy accessors control auto-running for
/// this queue, independently of Isolate::set_microtasks_policy().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestSetMicrotasksPolicyTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestSetMicrotasksPolicyTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestSetMicrotasksPolicyTest {
    pub unsafe fn test_body(&self) {
        let api_queue = self.microtask_queue().cast::<v8_microtask_queue::MicrotaskQueue>();
        api_queue.cast::<MicrotaskQueue>().set_microtasks_policy_2(MicrotasksPolicy::Explicit);
        expect_eq!(
            Ptr::to(&mut MicrotasksPolicy::Explicit),
            Ptr::to(&mut api_queue.cast::<MicrotaskQueue>().get_microtasks_policy()),
            MicrotasksPolicy,
            MicrotasksPolicy,
            c"MicrotasksPolicy::kExplicit",
            c"api_queue->GetMicrotasksPolicy()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            213
        );
        expect_eq!(
            Ptr::to(&mut MicrotasksPolicy::Explicit),
            Ptr::to(&mut self.microtask_queue().microtasks_policy()),
            MicrotasksPolicy,
            MicrotasksPolicy,
            c"MicrotasksPolicy::kExplicit",
            c"microtask_queue()->microtasks_policy()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            215
        );
        let mut ran = false;
        self.enqueue::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(Ptr::to(
            &mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure { ran: ran.p() },
        ));
        // With Explicit, completing a script run does not drain this queue.
        self.run_js(c"0".p());
        expect_false!(ran, c"../../test/unittests/execution/microtask-queue-unittest.cc", c"ran", 221);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"1",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            222
        );
        // With Auto it does.
        api_queue.cast::<MicrotaskQueue>().set_microtasks_policy_2(MicrotasksPolicy::Auto);
        expect_eq!(
            Ptr::to(&mut MicrotasksPolicy::Auto),
            Ptr::to(&mut api_queue.cast::<MicrotaskQueue>().get_microtasks_policy()),
            MicrotasksPolicy,
            MicrotasksPolicy,
            c"MicrotasksPolicy::kAuto",
            c"api_queue->GetMicrotasksPolicy()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            226
        );
        self.run_js(c"0".p());
        expect_true!(ran, c"../../test/unittests/execution/microtask-queue-unittest.cc", c"ran", 228);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            229
        );
    }
}

pub static MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_set_microtasks_policy_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestSetMicrotasksPolicyTest::add_to_registry();
}

impl MicrotaskQueueTestSetMicrotasksPolicyTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure {
    pub ran: Ptr<bool>,
}

impl MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) { *self.ran.m() = true; }
}

impl MicrotaskQueueTestSetMicrotasksPolicyTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // The public v8::MicrotaskQueue policy accessors control auto-running for
        // this queue, independently of Isolate::set_microtasks_policy().
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        210,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"SetMicrotasksPolicy".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        210,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE, 1));
        // The public v8::MicrotaskQueue policy accessors control auto-running for
        // this queue, independently of Isolate::set_microtasks_policy().
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestSetMicrotasksPolicyTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestSetMicrotasksPolicyTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestSetMicrotasksPolicyTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestSetMicrotasksPolicyTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestSetMicrotasksPolicyTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestSetMicrotasksPolicyTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestSetMicrotasksPolicyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestSetMicrotasksPolicyTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestSetMicrotasksPolicyTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestSetMicrotasksPolicyTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestSetMicrotasksPolicyTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

/// Check for a buffer growth.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestBufferGrowthTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestBufferGrowthTest {
    pub unsafe fn test_body(&self) {
        let mut count: i32 = 0;
        // Enqueue and flush the queue first to have non-zero |start|.
        self.enqueue::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(Ptr::to(
            &mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure { count: count.p() },
        ));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().run_microtasks(self.isolate())),
            i32,
            i32,
            c"1",
            c"microtask_queue()->RunMicrotasks(isolate())",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            238
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_isize_i32(c"0".p(), c"microtask_queue()->capacity()".p(), Ptr::to(&mut 0), Ptr::to(&mut self.microtask_queue().capacity())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        240,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            241
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().start()),
            i32,
            isize,
            c"1",
            c"microtask_queue()->start()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            242
        );
        // Fill the queue with Microtasks.
        let mut i: i32 = 1;
        while i as isize <= *MINIMUM_CAPACITY.p() {
            self.enqueue::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(Ptr::to(
                &mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 { count: count.p(), i },
            ));
            i = i.wrapping_add(1);
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"MicrotaskQueue::kMinimumCapacity".p(), c"microtask_queue()->capacity()".p(), *MINIMUM_CAPACITY.p(), self.microtask_queue().capacity()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        248,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"MicrotaskQueue::kMinimumCapacity".p(), c"microtask_queue()->size()".p(), *MINIMUM_CAPACITY.p(), self.microtask_queue().size()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        249,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Add another to grow the ring buffer.
        self.enqueue::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(Ptr::to(
            &mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 { count: count.p() },
        ));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_isize_isize(c"MicrotaskQueue::kMinimumCapacity".p(), c"microtask_queue()->capacity()".p(), MINIMUM_CAPACITY.p(), Ptr::to(&mut self.microtask_queue().capacity())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        254,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"MicrotaskQueue::kMinimumCapacity + 1".p(), c"microtask_queue()->size()".p(), (*MINIMUM_CAPACITY.p()).wrapping_add(1), self.microtask_queue().size()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        255,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Run all pending Microtasks to ensure they run in the proper order.
        expect_eq!(
            Ptr::to(&mut (*MINIMUM_CAPACITY.p()).wrapping_add(1)),
            Ptr::to(&mut self.microtask_queue().run_microtasks(self.isolate())),
            isize,
            i32,
            c"MicrotaskQueue::kMinimumCapacity + 1",
            c"microtask_queue()->RunMicrotasks(isolate())",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            259
        );
        expect_eq_2!(
            Ptr::to(&mut (*MINIMUM_CAPACITY.p()).wrapping_add(2)),
            count.p(),
            isize,
            i32,
            c"MicrotaskQueue::kMinimumCapacity + 2",
            c"count",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            260
        );
    }
}

pub static MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_buffer_growth_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestBufferGrowthTest::add_to_registry();
}

impl MicrotaskQueueTestBufferGrowthTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestTestBodyClosure {
    pub count: Ptr<i32>,
}

impl MicrotaskQueueTestBufferGrowthTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut {
                let v = *self.count;
                *self.count.m() = v.wrapping_add(1);
                v
            }),
            i32,
            i32,
            c"0",
            c"count++",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            237
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 {
    pub count: Ptr<i32>,
    pub i: i32,
}

impl MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        let mut gtest_ar = rt::room!(AssertionResult);
        let v = *self.count;
        *self.count.m() = v.wrapping_add(1);
        EqHelper::compare::<_, i32, ()>(gtest_ar.p(), c"i".p(), c"count++".p(), self.i.p(), Ptr::to(&mut { v }));
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                    246,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 {
    pub count: Ptr<i32>,
}

impl MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) {
        expect_eq_2!(
            Ptr::to(&mut (*MINIMUM_CAPACITY.p()).wrapping_add(1)),
            Ptr::to(&mut {
                let v = *self.count;
                *self.count.m() = v.wrapping_add(1);
                v
            }),
            isize,
            i32,
            c"MicrotaskQueue::kMinimumCapacity + 1",
            c"count++",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            252
        );
    }
}

impl MicrotaskQueueTestBufferGrowthTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Check for a buffer growth.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        233,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"BufferGrowth".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        233,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE, 1));
        // Check for a buffer growth.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestBufferGrowthTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestBufferGrowthTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestBufferGrowthTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestBufferGrowthTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestBufferGrowthTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestBufferGrowthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestBufferGrowthTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestBufferGrowthTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestBufferGrowthTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestBufferGrowthTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

/// Pending Microtasks in MicrotaskQueues are strong roots. Ensure they are
/// visited exactly once.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestVisitRootTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestVisitRootTest {
    pub unsafe fn test_body(&self) {
        // Ensure that the ring buffer has separate in-use region.
        let mut i: i32 = 0;
        while (i as isize) < *MINIMUM_CAPACITY.p() / 2 + 1 {
            self.enqueue::<MicrotaskQueueTestVisitRootTestTestBodyClosure>(Ptr::to(
                &mut MicrotaskQueueTestVisitRootTestTestBodyClosure { _empty: 0 },
            ));
            i = i.wrapping_add(1);
        }
        expect_eq!(
            Ptr::to(&mut (*MINIMUM_CAPACITY.p() / 2 + 1)),
            Ptr::to(&mut self.microtask_queue().run_microtasks(self.isolate())),
            isize,
            i32,
            c"MicrotaskQueue::kMinimumCapacity / 2 + 1",
            c"microtask_queue()->RunMicrotasks(isolate())",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            271
        );
        rt::scoped!(vector<TaggedObject, allocator<TaggedObject>>, expected = vector::<TaggedObject, allocator<TaggedObject>>::new());
        let mut i: i32 = 0;
        while (i as isize) < *MINIMUM_CAPACITY.p() / 2 + 1 {
            let microtask =
                self.new_microtask(Ptr::to(&mut MicrotaskQueueTestVisitRootTestTestBodyClosure_2 { _empty: 0 }));
            expected.push_back_move(TaggedObject::from_tagged_impl(microtask.deref().base.base));
            self.microtask_queue().enqueue_microtask(microtask.deref());
            i = i.wrapping_add(1);
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_isize_isize(c"microtask_queue()->start() + microtask_queue()->size()".p(), c"microtask_queue()->capacity()".p(), Ptr::to(&mut self.microtask_queue().start().wrapping_add(self.microtask_queue().size())), Ptr::to(&mut self.microtask_queue().capacity())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                        280,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(RecordingVisitor, visitor = RecordingVisitor::new());
        self.microtask_queue().iterate_microtasks(visitor.p().cast());
        rt::scoped!(vector<TaggedObject, allocator<TaggedObject>>, actual = vector::new_copy(visitor.visited()));
        sort::<_, Ptr<TaggedObject>, _, __unwrap_iter_impl<__wrap_iter<Ptr<TaggedObject>>>>(
            expected.begin_mut(),
            expected.end_mut(),
        );
        sort::<_, Ptr<TaggedObject>, _, __unwrap_iter_impl<__wrap_iter<Ptr<TaggedObject>>>>(
            actual.begin_mut(),
            actual.end_mut(),
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_vector::<TaggedObject>(c"expected".p(), c"actual".p(), expected.p(), actual.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                    288,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_visit_root_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestVisitRootTest::add_to_registry();
}

impl MicrotaskQueueTestVisitRootTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTestTestBodyClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl MicrotaskQueueTestVisitRootTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Pending Microtasks in MicrotaskQueues are strong roots. Ensure they are
        // visited exactly once.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        265,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"VisitRoot".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        265,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE, 1));
        // Pending Microtasks in MicrotaskQueues are strong roots. Ensure they are
        // visited exactly once.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestVisitRootTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestVisitRootTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestVisitRootTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestVisitRootTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestVisitRootTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestVisitRootTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestVisitRootTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestVisitRootTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestVisitRootTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestVisitRootTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestPromiseHandlerContextTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestPromiseHandlerContextTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestPromiseHandlerContextTest {
    pub unsafe fn test_body(&self) {
        self.microtask_queue().set_microtasks_policy(MicrotasksPolicy::Explicit);
        let v8_context2 = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let v8_context3 = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let v8_context4 = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context2 = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(v8_context2.deref()),
        );
        let context3 = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(v8_context3.deref()),
        );
        let context4 = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(v8_context3.deref()),
        );
        context2
            .native_context()
            .set_microtask_queue(IsolateForPointerCompression::new(self.isolate()), self.microtask_queue());
        context3
            .native_context()
            .set_microtask_queue(IsolateForPointerCompression::new(self.isolate()), self.microtask_queue());
        context4
            .native_context()
            .set_microtask_queue(IsolateForPointerCompression::new(self.isolate()), self.microtask_queue());
        // Create a JSFunction on |context2|
        let handler: DirectHandle<JSFunction>;
        {
            rt::object!(scope = ContextScope::construct(v8_context2));
            handler = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"()=>{}".p()));
            expect_eq_2!(
                Ptr::to(&mut context2.deref()),
                Ptr::to(
                    &mut JSReceiver::get_context_for_microtask(DirectHandle::from_direct_handle_js_function(handler))
                        .to_handle_checked()
                        .deref()
                ),
                Tagged<contexts::Context>,
                Tagged<NativeContext>,
                c"*context2",
                c"*JSReceiver::GetContextForMicrotask(handler).ToHandleChecked()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                316
            );
        }
        // Create a JSProxy on |context3|.
        let proxy: DirectHandle<JSProxy>;
        let revoked_proxy: DirectHandle<JSProxy>;
        {
            rt::object!(scope = ContextScope::construct(v8_context3));
            assert_true!(Ptr::to(&mut v8_context3.global().set(v8_context3, Local::from_local(self.new_string(c"handler".p())), Local::from_local_function(Utils::to_local_js_function(handler)))).from_just_move(), c"../../test/unittests/execution/microtask-queue-unittest.cc", c"v8_context3->Global() ->Set(v8_context3, NewString(\"handler\"), Utils::ToLocal(handler)) .FromJust()", 325);
            proxy = <DirectHandle<JSProxy>>::from_handle(self.run_js_js_proxy(c"new Proxy(handler, {})".p()));
            revoked_proxy = <DirectHandle<JSProxy>>::from_handle(
                self.run_js_js_proxy(c"let {proxy, revoke} = Proxy.revocable(handler, {});revoke();proxy".p()),
            );
            expect_eq!(
                Ptr::to(&mut context2.deref()),
                Ptr::to(
                    &mut JSReceiver::get_context_for_microtask(DirectHandle::from_direct_handle_js_proxy(proxy))
                        .to_handle_checked()
                        .deref()
                ),
                Tagged<contexts::Context>,
                Tagged<NativeContext>,
                c"*context2",
                c"*JSReceiver::GetContextForMicrotask(proxy).ToHandleChecked()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                332
            );
            expect_true_2!(
                JSReceiver::get_context_for_microtask(DirectHandle::from_direct_handle_js_proxy(revoked_proxy))
                    .is_null(),
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                c"JSReceiver::GetContextForMicrotask(revoked_proxy).is_null()",
                333
            );
        }
        // Create a JSBoundFunction on |context4|.
        // Note that its CreationContext and ContextForTaskCancellation is |context2|.
        let bound: DirectHandle<JSBoundFunction>;
        {
            rt::object!(scope = ContextScope::construct(v8_context4));
            assert_true!(Ptr::to(&mut v8_context4.global().set(v8_context4, Local::from_local(self.new_string(c"handler".p())), Local::from_local_function(Utils::to_local_js_function(handler)))).from_just_move(), c"../../test/unittests/execution/microtask-queue-unittest.cc", c"v8_context4->Global() ->Set(v8_context4, NewString(\"handler\"), Utils::ToLocal(handler)) .FromJust()", 343);
            bound = <DirectHandle<JSBoundFunction>>::from_handle(self.run_js_js_bound_function(c"handler.bind()".p()));
            expect_eq_2!(
                Ptr::to(&mut context2.deref()),
                Ptr::to(
                    &mut JSReceiver::get_context_for_microtask(DirectHandle::from_direct_handle_js_bound_function(
                        bound
                    ))
                    .to_handle_checked()
                    .deref()
                ),
                Tagged<contexts::Context>,
                Tagged<NativeContext>,
                c"*context2",
                c"*JSReceiver::GetContextForMicrotask(bound).ToHandleChecked()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                346
            );
        }
        // Give the objects to the main context.
        self.set_global_property(c"handler".p(), Local::from_local_function(Utils::to_local_js_function(handler)));
        self.set_global_property(c"proxy".p(), Local::from_local_proxy(Utils::to_local_js_proxy(proxy)));
        self.set_global_property(
            c"revoked_proxy".p(),
            Local::from_local_proxy(Utils::to_local_js_proxy(revoked_proxy)),
        );
        self.set_global_property(
            c"bound".p(),
            Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSBoundFunction, _, _>(bound))),
        );
        self.run_js(c"Promise.resolve().then(handler);Promise.reject().catch(proxy);Promise.resolve().then(revoked_proxy);Promise.resolve().then(bound);".p());
        assert_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"4",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            360
        );
        let microtask1 = <DirectHandle<Microtask>>::with_object(self.microtask_queue().get(0), self.isolate());
        assert_true!(
            is_promise_fulfill_reaction_job_task(microtask1.deref().base),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsPromiseFulfillReactionJobTask(*microtask1)",
            362
        );
        expect_eq!(
            Ptr::to(&mut context2.deref()),
            Ptr::to(
                &mut cast::<PromiseFulfillReactionJobTask, Microtask, _, DirectHandle<PromiseFulfillReactionJobTask>>(
                    microtask1
                )
                .context()
            ),
            Tagged<contexts::Context>,
            Tagged<contexts::Context>,
            c"*context2",
            c"Cast<PromiseFulfillReactionJobTask>(microtask1)->context()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            364
        );
        let microtask2 = <DirectHandle<Microtask>>::with_object(self.microtask_queue().get(1), self.isolate());
        assert_true!(
            is_promise_reject_reaction_job_task(microtask2.deref().base),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsPromiseRejectReactionJobTask(*microtask2)",
            367
        );
        expect_eq!(
            Ptr::to(&mut context2.deref()),
            Ptr::to(
                &mut cast::<PromiseRejectReactionJobTask, Microtask, _, DirectHandle<PromiseRejectReactionJobTask>>(
                    microtask2
                )
                .context()
            ),
            Tagged<contexts::Context>,
            Tagged<contexts::Context>,
            c"*context2",
            c"Cast<PromiseRejectReactionJobTask>(microtask2)->context()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            369
        );
        let microtask3 = <DirectHandle<Microtask>>::with_object(self.microtask_queue().get(2), self.isolate());
        assert_true!(
            is_promise_fulfill_reaction_job_task(microtask3.deref().base),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsPromiseFulfillReactionJobTask(*microtask3)",
            372
        );
        // |microtask3| corresponds to a PromiseReaction for |revoked_proxy|.
        // As |revoked_proxy| doesn't have a context, the current context should be
        // used as the fallback context.
        expect_eq!(
            Ptr::to(&mut self.native_context().deref()),
            Ptr::to(
                &mut cast::<PromiseFulfillReactionJobTask, Microtask, _, DirectHandle<PromiseFulfillReactionJobTask>>(
                    microtask3
                )
                .context()
            ),
            Tagged<NativeContext>,
            Tagged<contexts::Context>,
            c"*native_context()",
            c"Cast<PromiseFulfillReactionJobTask>(microtask3)->context()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            377
        );
        let microtask4 = <DirectHandle<Microtask>>::with_object(self.microtask_queue().get(3), self.isolate());
        assert_true!(
            is_promise_fulfill_reaction_job_task(microtask4.deref().base),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsPromiseFulfillReactionJobTask(*microtask4)",
            380
        );
        expect_eq!(
            Ptr::to(&mut context2.deref()),
            Ptr::to(
                &mut cast::<PromiseFulfillReactionJobTask, Microtask, _, DirectHandle<PromiseFulfillReactionJobTask>>(
                    microtask4
                )
                .context()
            ),
            Tagged<contexts::Context>,
            Tagged<contexts::Context>,
            c"*context2",
            c"Cast<PromiseFulfillReactionJobTask>(microtask4)->context()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            382
        );
        v8_context4.detach_global();
        v8_context3.detach_global();
        v8_context2.detach_global();
    }
}

pub static MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_promise_handler_context_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestPromiseHandlerContextTest::add_to_registry();
}

impl MicrotaskQueueTestPromiseHandlerContextTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        291,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"PromiseHandlerContext".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        291,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestPromiseHandlerContextTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestPromiseHandlerContextTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestPromiseHandlerContextTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestPromiseHandlerContextTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestPromiseHandlerContextTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestPromiseHandlerContextTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestPromiseHandlerContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestPromiseHandlerContextTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestPromiseHandlerContextTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestPromiseHandlerContextTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestPromiseHandlerContextTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalEnqueueTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalEnqueueTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalEnqueueTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            390
        );
        // Detach MicrotaskQueue from the current context.
        self.context().detach_global();
        // No microtask should be enqueued after detach_global call.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            396
        );
        self.run_js(c"Promise.resolve().then(()=>{})".p());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            398
        );
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_enqueue_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalEnqueueTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalEnqueueTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        389,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_Enqueue".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        389,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalEnqueueTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalEnqueueTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalEnqueueTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalEnqueueTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalEnqueueTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalEnqueueTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestDetachGlobalEnqueueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalEnqueueTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalEnqueueTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalEnqueueTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalEnqueueTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalRunTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalRunTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalRunTest {
    pub unsafe fn test_body(&self) {
        self.microtask_queue().set_microtasks_policy(MicrotasksPolicy::Explicit);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            403
        );
        // Enqueue microtasks to the current context.
        let ran = <DirectHandle<JSArray>>::from_handle(self.run_js_js_array(c"var ran = [false, false, false, false];Promise.resolve().then(() => { ran[0] = true; });Promise.reject().catch(() => { ran[1] = true; });ran".p()));
        let function =
            <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"(function() { ran[2] = true; })".p()));
        let callable = self.factory().new_callable_task(
            DirectHandle::from_direct_handle_js_function(function),
            Utils::open_direct_handle_context(self.context().deref()),
        );
        self.microtask_queue().enqueue_microtask(Tagged::from_tagged(callable.deref()));
        // The handler should not run at this point.
        let num_expected_tasks: i32 = 3;
        for i in 0..num_expected_tasks {
            expect_true_2!(
                is_false_object(
                    Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(ran), i as u32)
                        .to_handle_checked_2()
                        .deref_object()
                ),
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                c"IsFalse(*Object::GetElement(isolate(), ran, i).ToHandleChecked())",
                422
            );
        }
        expect_eq!(
            num_expected_tasks.p(),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"kNumExpectedTasks",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            424
        );
        // Detach MicrotaskQueue from the current context.
        self.context().detach_global();
        // run_microtasks processes pending Microtasks, but Microtasks that are
        // associated to a detached context should be cancelled and should not take
        // effect.
        self.microtask_queue().run_microtasks(self.isolate());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            433
        );
        for i in 0..num_expected_tasks {
            expect_true_2!(
                is_false_object(
                    Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(ran), i as u32)
                        .to_handle_checked_2()
                        .deref_object()
                ),
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                c"IsFalse(*Object::GetElement(isolate(), ran, i).ToHandleChecked())",
                436
            );
        }
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_run_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalRunTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalRunTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        401,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_Run".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        401,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalRunTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalRunTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalRunTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalRunTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalRunTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalRunTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestDetachGlobalRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalRunTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalRunTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalRunTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalRunTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest {
    pub unsafe fn test_body(&self) {
        self.microtask_queue().set_microtasks_policy(MicrotasksPolicy::Explicit);
        self.run_js(
            c"var resolve;var promise = new Promise(r => { resolve = r; });promise.then(() => {});resolve({});".p(),
        );
        // A PromiseResolveThenableJobTask is pending in the MicrotaskQueue.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"1",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            449
        );
        // Detach MicrotaskQueue from the current context.
        self.context().detach_global();
        // run_microtasks processes the pending Microtask, but Microtasks that are
        // associated to a detached context should be cancelled and should not take
        // effect.
        // As PromiseResolveThenableJobTask queues another task for resolution,
        // the return value is 2 if it ran.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().run_microtasks(self.isolate())),
            i32,
            i32,
            c"1",
            c"microtask_queue()->RunMicrotasks(isolate())",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            459
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            460
        );
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_GTEST_REGISTERING_DUMMY:
    rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_promise_resolve_thenable_job_task_test_gtest_registering_dummy()
{
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        440,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_PromiseResolveThenableJobTask".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        440,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest),
    pub setup: unsafe fn(
        *mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest {
    pub unsafe fn test_body(&self) {
        self.microtask_queue().set_microtasks_policy(MicrotasksPolicy::Explicit);
        let result = <DirectHandle<JSArray>>::from_handle(self.run_js_js_array(c"let result = [false];result".p()));
        let then = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"() => { result[0] = true; }".p()));
        let stale_promise: DirectHandle<JSPromise>;
        {
            // Create a context with its own microtask queue.
            rt::object!(
                sub_microtask_queue =
                    BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::construct_microtask_queue(
                        MicrotaskQueue::make(self.isolate()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_44_VALUE.p() })
                    )
            );
            sub_microtask_queue.set_microtasks_policy(MicrotasksPolicy::Explicit);
            let sub_context = Context::make(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                /* extensions= */ Ptr::null(),
                /* global_template= */ MaybeLocal::<ObjectTemplate>::new(),
                /* global_object= */ MaybeLocal::<Value>::new(),
                /* internal_fields_deserializer= */ DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                get_raw(sub_microtask_queue).cast(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            {
                rt::object!(scope = ContextScope::construct(sub_context));
                check!(Ptr::to(&mut sub_context.global().set(sub_context, Local::from_local(self.new_string(c"then".p())), Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSFunction, _, _>(then))))).from_just_move(), c"sub_context->Global() ->Set(sub_context, NewString(\"then\"), Utils::ToLocal(Cast<JSReceiver>(then))) .FromJust()");
                assert_eq!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut self.microtask_queue().size()),
                    i32,
                    isize,
                    c"0",
                    c"microtask_queue()->size()",
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    494
                );
                assert_eq!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut sub_microtask_queue.size()),
                    i32,
                    isize,
                    c"0",
                    c"sub_microtask_queue->size()",
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    495
                );
                assert_true!(
                    is_false_object(
                        Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                            .to_handle_checked_2()
                            .deref_object()
                    ),
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
                    497
                );
                // With a regular thenable, a microtask is queued on the sub-context.
                self.run_js_js_promise(c"Promise.resolve({ then: cb => cb(1) })".p());
                expect_eq!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut self.microtask_queue().size()),
                    i32,
                    isize,
                    c"0",
                    c"microtask_queue()->size()",
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    501
                );
                expect_eq!(
                    Ptr::to(&mut 1),
                    Ptr::to(&mut sub_microtask_queue.size()),
                    i32,
                    isize,
                    c"1",
                    c"sub_microtask_queue->size()",
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    502
                );
                expect_true!(
                    is_false_object(
                        Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                            .to_handle_checked_2()
                            .deref_object()
                    ),
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
                    504
                );
                // But when the `then` method comes from another context, a microtask is
                // instead queued on the main context.
                stale_promise =
                    <DirectHandle<JSPromise>>::from_handle(self.run_js_js_promise(c"Promise.resolve({ then })".p()));
                expect_eq!(
                    Ptr::to(&mut 1),
                    Ptr::to(&mut self.microtask_queue().size()),
                    i32,
                    isize,
                    c"1",
                    c"microtask_queue()->size()",
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    509
                );
                expect_eq!(
                    Ptr::to(&mut 1),
                    Ptr::to(&mut sub_microtask_queue.size()),
                    i32,
                    isize,
                    c"1",
                    c"sub_microtask_queue->size()",
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    510
                );
                expect_true_2!(
                    is_false_object(
                        Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                            .to_handle_checked_2()
                            .deref_object()
                    ),
                    c"../../test/unittests/execution/microtask-queue-unittest.cc",
                    c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
                    512
                );
            }
            sub_context.detach_global();
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"1",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            518
        );
        expect_true!(
            is_false_object(
                Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
            520
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.microtask_queue().run_microtasks(self.isolate())),
            i32,
            i32,
            c"1",
            c"microtask_queue()->RunMicrotasks(isolate())",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            522
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.microtask_queue().size()),
            i32,
            isize,
            c"0",
            c"microtask_queue()->size()",
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            523
        );
        expect_true_2!(
            is_true_object(
                Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsTrue(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
            525
        );
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_resolve_thenable_foreign_then_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        463,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_ResolveThenableForeignThen".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        463,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest),
    pub setup: unsafe fn(
        *mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest {
    pub unsafe fn test_body(&self) {
        self.microtask_queue().set_microtasks_policy(MicrotasksPolicy::Explicit);
        // A native promise object built in the main context.
        let resolution = <DirectHandle<JSPromise>>::from_handle(self.run_js_js_promise(c"Promise.resolve(true)".p()));
        // Create a context with its own microtask queue.
        rt::object!(
            sub_microtask_queue = BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::construct_microtask_queue(
                MicrotaskQueue::make(self.isolate()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() })
            )
        );
        sub_microtask_queue.set_microtasks_policy(MicrotasksPolicy::Explicit);
        let sub_context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            /* extensions= */ Ptr::null(),
            /* global_template= */ MaybeLocal::<ObjectTemplate>::new(),
            /* global_object= */ MaybeLocal::<Value>::new(),
            /* internal_fields_deserializer= */ DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            get_raw(sub_microtask_queue).cast(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        {
            rt::object!(scope = ContextScope::construct(sub_context));
            check!(Ptr::to(&mut sub_context.global().set(sub_context, Local::from_local(self.new_string(c"resolution".p())), Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSPromise, _, _>(resolution))))).from_just_move(), c"sub_context->Global() ->Set(sub_context, NewString(\"resolution\"), Utils::ToLocal(Cast<JSReceiver>(resolution))) .FromJust()");
            // A native promise object built in the sub-context.
            let sub_resolution =
                <DirectHandle<JSPromise>>::from_handle(self.run_js_js_promise(c"Promise.resolve(true)".p()));
            check!(Ptr::to(&mut sub_context.global().set(sub_context, Local::from_local(self.new_string(c"sub_resolution".p())), Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSPromise, _, _>(sub_resolution))))).from_just_move(), c"sub_context->Global() ->Set(sub_context, NewString(\"sub_resolution\"), Utils::ToLocal(Cast<JSReceiver>(sub_resolution))) .FromJust()");
            assert_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut self.microtask_queue().size()),
                i32,
                isize,
                c"0",
                c"microtask_queue()->size()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                564
            );
            assert_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut sub_microtask_queue.size()),
                i32,
                isize,
                c"0",
                c"sub_microtask_queue->size()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                565
            );
            // With a resolution from the sub-context, a microtask is enqueued on the
            // sub-context.
            self.run_js_js_promise(c"(async () => { await sub_resolution; })()".p());
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut self.microtask_queue().size()),
                i32,
                isize,
                c"0",
                c"microtask_queue()->size()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                570
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut sub_microtask_queue.size()),
                i32,
                isize,
                c"1",
                c"sub_microtask_queue->size()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                571
            );
            // But when the resolution comes from the main context, a microtask is
            // enqueued on the main context.
            self.run_js_js_promise(c"(async () => { await resolution; })()".p());
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut self.microtask_queue().size()),
                i32,
                isize,
                c"1",
                c"microtask_queue()->size()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                576
            );
            expect_eq_2!(
                Ptr::to(&mut 1),
                Ptr::to(&mut sub_microtask_queue.size()),
                i32,
                isize,
                c"1",
                c"sub_microtask_queue->size()",
                c"../../test/unittests/execution/microtask-queue-unittest.cc",
                577
            );
        }
        sub_context.detach_global();
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_resolve_thenable_native_then_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        528,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_ResolveThenableNativeThen".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        528,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest),
    pub setup: unsafe fn(
        *mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                        base.base_with_param_interface
                    ))
                    .cast::<MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalHandlerContextTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalHandlerContextTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalHandlerContextTest {
    pub unsafe fn test_body(&self) {
        // enqueue_microtask should use the context associated to the handler instead
        // of the current context. E.g.
        //   // At Context A.
        //   let resolved = Promise.resolve();
        //   // Call detach_global on A, so that microtasks associated to A is
        //   // cancelled.
        //
        //   // At Context B.
        //   let handler = () => {
        //     console.log("here");
        //   };
        //   // The microtask to run |handler| should be associated to B instead of A,
        //   // so that handler runs even |resolved| is on the detached context A.
        //   resolved.then(handler);

        let results =
            <DirectHandle<JSReceiver>>::from_handle_js_object(self.isolate().factory().new_js_object_with_null_proto());
        // These belong to a stale Context.
        let sub_context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let stale_resolved_promise: DirectHandle<JSPromise>;
        let stale_rejected_promise: DirectHandle<JSPromise>;
        let stale_handler: DirectHandle<JSReceiver>;
        {
            rt::object!(scope = ContextScope::construct(sub_context));
            stale_resolved_promise =
                <DirectHandle<JSPromise>>::from_handle(self.run_js_js_promise(c"Promise.resolve()".p()));
            stale_rejected_promise =
                <DirectHandle<JSPromise>>::from_handle(self.run_js_js_promise(c"Promise.reject()".p()));
            stale_handler = <DirectHandle<JSReceiver>>::from_handle(
                self.run_js_js_receiver(c"(results, label) => {  results[label] = true;}".p()),
            );
        }
        // detach_global() cancels all microtasks associated to the context.
        sub_context.detach_global();
        sub_context.base.clear();
        self.set_global_property(c"results".p(), Local::from_local_object(Utils::to_local_js_receiver(results)));
        self.set_global_property(
            c"stale_resolved_promise".p(),
            Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSPromise, _, _>(
                stale_resolved_promise,
            ))),
        );
        self.set_global_property(
            c"stale_rejected_promise".p(),
            Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSPromise, _, _>(
                stale_rejected_promise,
            ))),
        );
        self.set_global_property(
            c"stale_handler".p(),
            Local::from_local_object(Utils::to_local_js_receiver(stale_handler)),
        );
        // Set valid handlers to stale promises.
        self.run_js(c"stale_resolved_promise.then(() => {  results['stale_resolved_promise'] = true;})".p());
        self.run_js(c"stale_rejected_promise.catch(() => {  results['stale_rejected_promise'] = true;})".p());
        self.microtask_queue().run_microtasks(self.isolate());
        expect_true!(
            Ptr::to(&mut JSReceiver::has_property_isolate(
                self.isolate(),
                results,
                self.name_from_chars::<23>(Ptr::new(rt::literal(b"stale_resolved_promise\0")))
            ))
            .from_just_move(),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_resolved_promise\")) .FromJust()",
            641
        );
        expect_true!(
            Ptr::to(&mut JSReceiver::has_property_isolate(
                self.isolate(),
                results,
                self.name_from_chars::<23>(Ptr::new(rt::literal(b"stale_rejected_promise\0")))
            ))
            .from_just_move(),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_rejected_promise\")) .FromJust()",
            644
        );
        // Set stale handlers to valid promises.
        self.run_js(c"Promise.resolve(    stale_handler.bind(null, results, 'stale_handler_resolve'))".p());
        self.run_js(c"Promise.reject(    stale_handler.bind(null, results, 'stale_handler_reject'))".p());
        self.microtask_queue().run_microtasks(self.isolate());
        expect_false!(
            Ptr::to(&mut JSReceiver::has_property_isolate(
                self.isolate(),
                results,
                self.name_from_chars::<22>(Ptr::new(rt::literal(b"stale_handler_resolve\0")))
            ))
            .from_just_move(),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_handler_resolve\")) .FromJust()",
            656
        );
        expect_false_2!(
            Ptr::to(&mut JSReceiver::has_property_isolate(
                self.isolate(),
                results,
                self.name_from_chars::<21>(Ptr::new(rt::literal(b"stale_handler_reject\0")))
            ))
            .from_just_move(),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_handler_reject\")) .FromJust()",
            659
        );
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_handler_context_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalHandlerContextTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalHandlerContextTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        584,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_HandlerContext".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        584,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalHandlerContextTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalHandlerContextTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalHandlerContextTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalHandlerContextTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalHandlerContextTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalHandlerContextTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestDetachGlobalHandlerContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalHandlerContextTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalHandlerContextTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalHandlerContextTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalHandlerContextTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalHandlerContextTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalHandlerContextTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalHandlerContextTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MicrotaskQueueTestDetachGlobalHandlerContextTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalChainTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalChainTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalChainTest {
    pub unsafe fn test_body(&self) {
        let sub_context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let stale_rejected_promise: DirectHandle<JSPromise> = {
            rt::object!(scope = ContextScope::construct(sub_context));
            <DirectHandle<JSPromise>>::from_handle(self.run_js_js_promise(c"Promise.reject()".p()))
        };
        sub_context.detach_global();
        sub_context.base.clear();
        self.set_global_property(
            c"stale_rejected_promise".p(),
            Local::from_local_object(Utils::to_local_js_receiver(cast::<JSReceiver, JSPromise, _, _>(
                stale_rejected_promise,
            ))),
        );
        let result = <DirectHandle<JSArray>>::from_handle(self.run_js_js_array(c"let result = [false];stale_rejected_promise  .then(() => {})  .catch(() => {    result[0] = true;  });result".p()));
        self.microtask_queue().run_microtasks(self.isolate());
        expect_true_2!(
            is_true_object(
                Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsTrue(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
            685
        );
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_chain_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalChainTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalChainTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        662,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_Chain".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        662,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalChainTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalChainTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalChainTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalChainTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalChainTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalChainTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestDetachGlobalChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalChainTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalChainTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalChainTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalChainTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalInactiveHandlerTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestDetachGlobalInactiveHandlerTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestDetachGlobalInactiveHandlerTest {
    pub unsafe fn test_body(&self) {
        let sub_context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        Utils::open_direct_handle_context(sub_context.deref())
            .native_context()
            .set_microtask_queue(IsolateForPointerCompression::new(self.isolate()), self.microtask_queue());
        let result: DirectHandle<JSArray>;
        let stale_handler: DirectHandle<JSFunction>;
        let stale_promise: DirectHandle<JSPromise>;
        {
            rt::object!(scope = ContextScope::construct(sub_context));
            result =
                <DirectHandle<JSArray>>::from_handle(self.run_js_js_array(c"var result = [false, false]; result".p()));
            stale_handler =
                <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(c"() => { result[0] = true; }".p()));
            stale_promise = <DirectHandle<JSPromise>>::from_handle(
                self.run_js_js_promise(c"var stale_promise = new Promise(()=>{});stale_promise".p()),
            );
            self.run_js(c"stale_promise.then(() => { result [1] = true; });".p());
        }
        sub_context.detach_global();
        sub_context.base.clear();
        // The context of |stale_handler| and |stale_promise| is detached at this
        // point.
        // Ensure that resolution handling for |stale_handler| is cancelled without
        // crash. Also, the resolution of |stale_promise| is also cancelled.

        self.set_global_property(
            c"stale_handler".p(),
            Local::from_local_function(Utils::to_local_js_function(stale_handler)),
        );
        self.run_js(c"%EnqueueMicrotask(stale_handler)".p());
        JSPromise::fulfill(
            stale_promise,
            DirectHandle::from_direct_handle_undefined_read_only(direct_handle_tagged(
                ReadOnlyRoots::from_isolate(self.isolate()).undefined_value(),
                self.isolate(),
            )),
        );
        self.microtask_queue().run_microtasks(self.isolate());
        expect_true!(
            is_false_object(
                Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 0)
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())",
            723
        );
        expect_true_2!(
            is_false_object(
                Object::get_element(self.isolate(), DirectHandle::from_direct_handle_js_array(result), 1)
                    .to_handle_checked_2()
                    .deref_object()
            ),
            c"../../test/unittests/execution/microtask-queue-unittest.cc",
            c"IsFalse(*Object::GetElement(isolate(), result, 1).ToHandleChecked())",
            725
        );
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_inactive_handler_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestDetachGlobalInactiveHandlerTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalInactiveHandlerTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        688,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"DetachGlobal_InactiveHandler".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        688,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalInactiveHandlerTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestDetachGlobalInactiveHandlerTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalInactiveHandlerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalInactiveHandlerTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalInactiveHandlerTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestDetachGlobalInactiveHandlerTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestDetachGlobalInactiveHandlerTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestMicrotasksScopeTest {
    pub base: MicrotaskQueueTest,
}

rt::derives!(MicrotaskQueueTestMicrotasksScopeTest, base: MicrotaskQueueTest);

impl MicrotaskQueueTestMicrotasksScopeTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr_ptr::<MicrotaskQueue>(c"isolate()->default_microtask_queue()".p(), c"microtask_queue()".p(), Ptr::to(&mut self.isolate().default_microtask_queue()), Ptr::to(&mut self.microtask_queue())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                            729,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        self.microtask_queue().set_microtasks_policy(MicrotasksPolicy::Scoped);
        let mut ran = false;
        {
            rt::object!(
                scope = MicrotasksScope::construct_with_v8_isolate(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    self.microtask_queue().cast(),
                    MicrotasksScopeType::RunMicrotasks
                )
            );
            self.enqueue::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(Ptr::to(
                &mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure { ran: ran.p() },
            ));
        }
        expect_true_2!(ran, c"../../test/unittests/execution/microtask-queue-unittest.cc", c"ran", 741);
    }
}

pub static MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_microtasks_scope_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        MicrotaskQueueTestMicrotasksScopeTest::add_to_registry();
}

impl MicrotaskQueueTestMicrotasksScopeTest {
    #[inline]
    pub unsafe fn destroy(&self) { MicrotaskQueueTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure {
    pub ran: Ptr<bool>,
}

impl MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        expect_false!(*self.ran, c"../../test/unittests/execution/microtask-queue-unittest.cc", c"ran", 737);
        *self.ran.m() = true;
    }
}

impl MicrotaskQueueTestMicrotasksScopeTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        728,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"MicrotaskQueueTest".p(),
                c"MicrotasksScope".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>())
                        .cast::<TestMetaFactory<Self, MicrotaskQueueTestConfig>>(),
                    TestMetaFactory::<Self, MicrotaskQueueTestConfig>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        728,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MicrotaskQueueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestMicrotasksScopeTestVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueueTestMicrotasksScopeTest),
    pub delete: unsafe fn(*mut MicrotaskQueueTestMicrotasksScopeTest),
    pub set_up: unsafe fn(*mut MicrotaskQueueTestMicrotasksScopeTest),
    pub tear_down: unsafe fn(*mut MicrotaskQueueTestMicrotasksScopeTest),
    pub test_body: unsafe fn(*mut MicrotaskQueueTestMicrotasksScopeTest),
    pub setup: unsafe fn(*mut MicrotaskQueueTestMicrotasksScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<MicrotaskQueueTestMicrotasksScopeTestVtable>,
    rt::VTable<WithParamInterfaceVtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MicrotaskQueueTestMicrotasksScopeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut MicrotaskQueueTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestMicrotasksScopeTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface))
                    .cast::<MicrotaskQueueTestMicrotasksScopeTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_microtask_queue_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<MicrotaskQueueTestConfig>,
) {
    gtest_microtask_queue_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_microtask_queue_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<MicrotaskQueueTestConfig>>,
) {
    if always_false() {
        test_not_empty::<MicrotaskQueueTestConfig>(
            |ret: Ptr<string>, info: Ptr<TestParamInfo<MicrotaskQueueTestConfig>>| {
                *ret.m() = string::with_value(
                    (if info.param.runtime_promise_hook {
                        Ptr::new(rt::literal(b"runtime\0"))
                    } else {
                        Ptr::new(rt::literal(b"builtin\0"))
                    })
                    .cast(),
                    rt::zeroed!(allocator<i8>),
                );
                let _name = rt::guard(ret);
                ret.add_assign_2(c"_".p());
                ret.add_assign_2(
                    (if info.param.callback_v8_data {
                        Ptr::new(rt::literal(b"v8data\0"))
                    } else {
                        Ptr::new(rt::literal(b"rawptr\0"))
                    })
                    .cast(),
                );
                core::mem::forget(_name);
                return;
            },
        );
        make_tuple_with_2_args::<
            ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
            GtestMicrotaskQueueTestEvalGenerateNameClosure,
            _,
            Ptr<GtestMicrotaskQueueTestEvalGenerateNameClosure>,
            TupleMicrotaskQueueTestConfig,
        >(
            values_with_4_args(
                MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: false },
                MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: true },
                MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: false },
                MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: true },
            ),
            Ptr::to(&mut GtestMicrotaskQueueTestEvalGenerateNameClosure { _empty: 0 }),
        );
    }
    (|ret: Ptr<string>, info: Ptr<TestParamInfo<MicrotaskQueueTestConfig>>| {
        *ret.m() = string::with_value(
            (if info.param.runtime_promise_hook {
                Ptr::new(rt::literal(b"runtime\0"))
            } else {
                Ptr::new(rt::literal(b"builtin\0"))
            })
            .cast(),
            rt::zeroed!(allocator<i8>),
        );
        let _name = rt::guard(ret);
        ret.add_assign_2(c"_".p());
        ret.add_assign_2(
            (if info.param.callback_v8_data {
                Ptr::new(rt::literal(b"v8data\0"))
            } else {
                Ptr::new(rt::literal(b"rawptr\0"))
            })
            .cast(),
        );
        core::mem::forget(_name);
        return;
    })(ret, info);
}

pub unsafe fn gtest_microtask_queue_test_eval_generator_plain(p0: *mut ParamGenerator<MicrotaskQueueTestConfig>) {
    gtest_microtask_queue_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_microtask_queue_test_eval_generator_(ret: Ptr<ParamGenerator<MicrotaskQueueTestConfig>>) {
    values_with_4_args(
        MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: false },
        MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: true },
        MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: false },
        MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: true },
    )
    .to_param_generator(ret);
}

pub static GTEST_MICROTASK_QUEUE_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_microtask_queue_test_dummy() {
    *GTEST_MICROTASK_QUEUE_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_microtask_queue_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"MicrotaskQueueTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        756,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_microtask_queue_test_eval_generator_plain),
                Some(gtest_microtask_queue_test_eval_generate_name_plain),
                c"../../test/unittests/execution/microtask-queue-unittest.cc".p(),
                756,
            )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestMicrotaskQueueTestEvalGenerateNameClosure {
    pub _empty: u8,
}
