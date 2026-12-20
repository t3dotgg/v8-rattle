// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/execution/microtask-queue-unittest.cc

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::include::{v8_isolate, v8_microtask_queue, v8_object};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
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
use crate::lib::functional::{Construct_6, __policy_func, __policy_storage, function_6};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrFnFunction, allocator};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleGtestMicrotaskQueueTestEvalGenerateNameClosure, make_tuple};
use crate::lib::vector::VectorObjectTaggedAllocator;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_not_null, check_null};
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::microtask_queue::{MINIMUM_CAPACITY, MicrotaskQueue};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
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
use crate::src::objects::microtask::{CallableTask, Microtask};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_false_object, is_true_object};
use crate::src::objects::promise::{PromiseFulfillReactionJobTask, PromiseReactionJobTask, PromiseRejectReactionJobTask};
use crate::src::objects::slots::{FullObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedUndefinedReadOnly};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_240_VALUE, SOURCE_LOCATION_IMPL_514_VALUE, SOURCE_LOCATION_IMPL_62_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_isize_isize, cmp_helper_lt_isize_i32, cmp_helper_lt_isize_isize,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterface_2,
    cmp_helper_ne_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_4;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoVtable, ParameterizedTestSuiteRegistry, TestMetaFactoryBase,
    TestMetaFactoryVtable, TestParamInfo, ValueArray_3, test_not_empty,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;

pub unsafe fn get_raw(ptr: *const BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>) -> *mut MicrotaskQueue {
    BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::get(ptr)
}

pub unsafe fn run_std_function(data: *mut rt::c_void) {
    rt::scoped!(UniquePtrFnFunction, f = UniquePtrFnFunction::with_p(data as *mut function_6));
    function_6::call(f.deref());
}

pub unsafe fn run_std_function_with_data(data: Local<Data>) {
    let ext = data.as_external();
    rt::scoped!(
        UniquePtrFnFunction,
        f = UniquePtrFnFunction::with_p(External::value(
            Local::<External>::arrow(&raw const ext),
            EXTERNAL_POINTER_TYPE_TAG_DEFAULT
        ) as *mut function_6)
    );
    function_6::call(f.deref());
}

pub unsafe fn run_std_function_with_data_plain(p0: usize) { run_std_function_with_data(rt::same_bytes(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithFinalizationRegistryMixin {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl WithFinalizationRegistryMixin {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::construct(p);
        *SAVE_FLAGS.p() = p;
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        check_not_null!(*SAVE_FLAGS.p(), c"(save_flags_) != nullptr");
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            SaveFlags::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
        *SAVE_FLAGS.p() = std::ptr::null_mut::<SaveFlags>();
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
        type_info: std::ptr::null(),
        slots: WithFinalizationRegistryMixinVtable {
            destroy: WithFinalizationRegistryMixin::destroy,
            delete: |p0| unsafe {
                WithFinalizationRegistryMixin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static SAVE_FLAGS: rt::Global<*mut SaveFlags> = rt::Global::new(std::ptr::null_mut::<SaveFlags>());

pub unsafe fn dummy_promise_hook_plain(p0: i32, p1: usize, p2: usize) {
    dummy_promise_hook(PromiseHookType::promise_hook_type(p0), rt::same_bytes(p1), rt::same_bytes(p2))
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
    pub base_with_internal_isolate_mixin:
        WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
    pub base_with_param_interface: WithParamInterface_2<MicrotaskQueueTestConfig>,
    pub microtask_queue: BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>,
}

impl MicrotaskQueueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::construct(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
        );
        (*this).base_with_param_interface = WithParamInterface_2::<MicrotaskQueueTestConfig>::new();
        *(this as *mut *const rt::Table) = &raw const MICROTASK_QUEUE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr = &raw const MICROTASK_QUEUE_TEST_VTABLE.0.1.slots as *const rt::Table;
        (*this).microtask_queue =
            BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_514_VALUE.p(),
            }));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MICROTASK_QUEUE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr = &raw const MICROTASK_QUEUE_TEST_VTABLE.0.1.slots as *const rt::Table;
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::destroy(&raw mut (*this).microtask_queue);
        WithParamInterface_2::<MicrotaskQueueTestConfig>::destroy(&raw mut (*this).base_with_param_interface);
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::destroy(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
        );
    }

    #[inline]
    pub unsafe fn new_microtask(
        this: *mut Self,
        f: *mut MicrotaskQueueTestVisitRootTestTestBodyClosure,
    ) -> DirectHandle<Microtask> {
        let closure = rt::operator_new(size_of::<function_6>()) as *mut function_6;
        function_6::construct::<MicrotaskQueueTestVisitRootTestTestBodyClosure>(closure, *f);
        let runner = DirectHandle::<Foreign>::from_handle(Factory::new_foreign::<83>(
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::factory(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
            if (*WithParamInterface_2::<MicrotaskQueueTestConfig>::get_param()).callback_v8_data {
                rt::fn_address(run_std_function_with_data_plain as unsafe fn(usize))
            } else {
                rt::fn_address(run_std_function as unsafe fn(*mut rt::c_void))
            },
            AllocationType::Young,
        ));
        let data: DirectHandle<Object> =
            if (*WithParamInterface_2::<MicrotaskQueueTestConfig>::get_param()).callback_v8_data {
                let ext_data = External::make(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    closure as *mut rt::c_void,
                    EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
                );
                Utils::open_direct_handle_external(Local::<External>::deref(&raw const ext_data))
            } else {
                DirectHandle::<Object>::from_handle_foreign(Factory::new_foreign::<84>(
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::factory(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                    closure as usize,
                    AllocationType::Young,
                ))
            };
        DirectHandle::<Microtask>::from_direct_handle_callback_task(Factory::new_callback_task(
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::factory(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
            runner,
            data,
        ))
    }

    #[inline]
    pub unsafe fn enqueue<F: Copy>(this: *mut Self, f: *mut F)
    where
        __policy_func<unsafe fn(*const __policy_storage)>: Construct_6<F>,
    {
        let closure = rt::operator_new(size_of::<function_6>()) as *mut function_6;
        function_6::construct::<F>(closure, *f);
        if (*WithParamInterface_2::<MicrotaskQueueTestConfig>::get_param()).callback_v8_data {
            let data = External::make(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                closure as *mut rt::c_void,
                EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
            );
            MicrotaskQueue::enqueue_microtask_isolate_fn_data(
                Self::microtask_queue(this),
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                Some(run_std_function_with_data_plain),
                Local::<Data>::from_local_external(data),
            );
        } else {
            MicrotaskQueue::enqueue_microtask_isolate_fn(
                Self::microtask_queue(this),
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                Some(run_std_function),
                closure as *mut rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn name_from_chars<const N: usize>(this: *mut Self, chars: *const [i8; N]) -> DirectHandle<Name> {
        DirectHandle::<Name>::from_handle_string(Factory::new_string_from_static_chars::<N>(
            Isolate::factory(
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                ),
            ),
            chars,
            AllocationType::Young,
        ))
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::assign_2(
            &raw mut (*this).microtask_queue,
            MicrotaskQueue::make(
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                ),
            ),
        );
        NativeContext::set_microtask_queue(
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::native_context(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            )
            .arrow()
            .arrow()
            .arrow(),
            IsolateForPointerCompression::new(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            )),
            Self::microtask_queue(this),
        );
        if (*WithParamInterface_2::<MicrotaskQueueTestConfig>::get_param()).runtime_promise_hook {
            // Use a PromiseHook to switch the implementation to resolve_promise
            // runtime, instead of resolve_promise builtin.
            v8_isolate::Isolate::set_promise_hook(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                Some(dummy_promise_hook_plain),
            );
        }
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        if !Self::microtask_queue(this).is_null() {
            MicrotaskQueue::run_microtasks(
                Self::microtask_queue(this),
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                ),
            );
            Context::detach_global(Local::<Context>::arrow(
                &WithContextMixinVtable::<WithFinalizationRegistryMixin>::context(
                    this as *const WithContextMixinVtable<WithFinalizationRegistryMixin>,
                ),
            ));
        }
    }

    #[inline]
    pub unsafe fn microtask_queue(this: *const Self) -> *mut MicrotaskQueue {
        get_raw(&raw const (*this).microtask_queue)
    }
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestVtable {
            destroy: MicrotaskQueueTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: MicrotaskQueueTest::set_up,
            tear_down: MicrotaskQueueTest::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTest, base_with_param_interface))
                        as *mut MicrotaskQueueTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTest, base_with_param_interface))
                        as *mut MicrotaskQueueTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTest, base_with_param_interface)) as *mut rt::c_void
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordingVisitor {
    pub base: RootVisitor,
    pub visited: VectorObjectTaggedAllocator,
}

impl RecordingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), visited: VectorObjectTaggedAllocator::new() };
        this.base.vptr = &raw const RECORDING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const RECORDING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        VectorObjectTaggedAllocator::destroy(&raw mut (*this).visited);
        RootVisitor::destroy(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut current = start;
        while current.base.ne(end.base) {
            VectorObjectTaggedAllocator::push_back_move_move(&raw mut (*this).visited, current.deref());
            SlotBaseFullObjectSlot::inc_2(&raw mut current.base);
        }
    }

    #[inline]
    pub unsafe fn visited(this: *const Self) -> *const VectorObjectTaggedAllocator { &raw const (*this).visited }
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
    unsafe fn destroy(this: *mut RecordingVisitor) { RecordingVisitor::destroy(this) }
}

pub static RECORDING_VISITOR_VTABLE: rt::Const<(rt::VTable<RecordingVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecordingVisitorVtable {
        destroy: RecordingVisitor::destroy,
        delete: |p0| unsafe {
            RecordingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RecordingVisitor::visit_root_pointers(p0, Root::root(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

/// Sanity check. Ensure a microtask is stored in a queue and run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestEnqueueAndRunTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestEnqueueAndRunTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut ran = false;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                &0,
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MicrotaskQueueTest::enqueue::<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure { this_: this, ran: &raw mut ran },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                *MINIMUM_CAPACITY.p(),
                MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::run_microtasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ran),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = MicrotaskQueueTestEnqueueAndRunTest::add_to_registry();
}

impl MicrotaskQueueTestEnqueueAndRunTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure {
    pub this_: *mut MicrotaskQueueTestEnqueueAndRunTest,
    pub ran: *mut bool,
}

impl MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*(*this).ran),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *(*this).ran = true;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MicrotaskQueue::has_microtasks_suppressions(
                        MicrotaskQueueTest::microtask_queue((*this).this_ as *const MicrotaskQueueTest)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"microtask_queue()->HasMicrotasksSuppressions()".as_ptr(),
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
    }
}

impl MicrotaskQueueTestEnqueueAndRunTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Sanity check. Ensure a microtask is stored in a queue and run.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            192,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"EnqueueAndRun".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        192,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_ENQUEUE_AND_RUN_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestEnqueueAndRunTestVtable {
            destroy: MicrotaskQueueTestEnqueueAndRunTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestEnqueueAndRunTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestEnqueueAndRunTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestEnqueueAndRunTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestEnqueueAndRunTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestEnqueueAndRunTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestEnqueueAndRunTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestEnqueueAndRunTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl Call for MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure::call(this) }
}

/// The public v8::MicrotaskQueue policy accessors control auto-running for
/// this queue, independently of Isolate::set_microtasks_policy().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestSetMicrotasksPolicyTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestSetMicrotasksPolicyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let api_queue = MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)
            as *mut v8_microtask_queue::MicrotaskQueue;
        MicrotaskQueue::set_microtasks_policy_2(api_queue as *mut MicrotaskQueue, MicrotasksPolicy::Explicit);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MicrotasksPolicy, MicrotasksPolicy>(
                &raw mut gtest_ar,
                c"MicrotasksPolicy::kExplicit".as_ptr(),
                c"api_queue->GetMicrotasksPolicy()".as_ptr(),
                &MicrotasksPolicy::Explicit,
                &MicrotaskQueue::get_microtasks_policy(api_queue as *const MicrotaskQueue),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MicrotasksPolicy, MicrotasksPolicy>(
                &raw mut gtest_ar,
                c"MicrotasksPolicy::kExplicit".as_ptr(),
                c"microtask_queue()->microtasks_policy()".as_ptr(),
                &MicrotasksPolicy::Explicit,
                &MicrotaskQueue::microtasks_policy(MicrotaskQueueTest::microtask_queue(
                    this as *const MicrotaskQueueTest,
                )),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut ran = false;
        MicrotaskQueueTest::enqueue::<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure { ran: &raw mut ran },
        );
        // With Explicit, completing a script run does not drain this queue.
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"0".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ran),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // With Auto it does.
        MicrotaskQueue::set_microtasks_policy_2(api_queue as *mut MicrotaskQueue, MicrotasksPolicy::Auto);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MicrotasksPolicy, MicrotasksPolicy>(
                &raw mut gtest_ar,
                c"MicrotasksPolicy::kAuto".as_ptr(),
                c"api_queue->GetMicrotasksPolicy()".as_ptr(),
                &MicrotasksPolicy::Auto,
                &MicrotaskQueue::get_microtasks_policy(api_queue as *const MicrotaskQueue),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"0".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ran),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_set_microtasks_policy_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestSetMicrotasksPolicyTest::add_to_registry();
}

impl MicrotaskQueueTestSetMicrotasksPolicyTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure {
    pub ran: *mut bool,
}

impl MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).ran = true; }
}

impl MicrotaskQueueTestSetMicrotasksPolicyTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // The public v8::MicrotaskQueue policy accessors control auto-running for
        // this queue, independently of Isolate::set_microtasks_policy().
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            210,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"SetMicrotasksPolicy".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        210,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_SET_MICROTASKS_POLICY_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestSetMicrotasksPolicyTestVtable {
            destroy: MicrotaskQueueTestSetMicrotasksPolicyTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestSetMicrotasksPolicyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestSetMicrotasksPolicyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestSetMicrotasksPolicyTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestSetMicrotasksPolicyTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestSetMicrotasksPolicyTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestSetMicrotasksPolicyTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestSetMicrotasksPolicyTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl Call for MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure::call(this) }
}

/// Check for a buffer growth.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestBufferGrowthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut count: i32 = 0;
        // Enqueue and flush the queue first to have non-zero |start|.
        MicrotaskQueueTest::enqueue::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure { count: &raw mut count },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::run_microtasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_isize_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                &0,
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->start()".as_ptr(),
                &1,
                &MicrotaskQueue::start(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Fill the queue with Microtasks.
        let mut i: i32 = 1;
        while i as isize <= *MINIMUM_CAPACITY.p() {
            MicrotaskQueueTest::enqueue::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 { count: &raw mut count, i },
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                *MINIMUM_CAPACITY.p(),
                MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                *MINIMUM_CAPACITY.p(),
                MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Add another to grow the ring buffer.
        MicrotaskQueueTest::enqueue::<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>(
            this as *mut MicrotaskQueueTest,
            &mut MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 { count: &raw mut count },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_isize_isize(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                MINIMUM_CAPACITY.p(),
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                (*MINIMUM_CAPACITY.p()).wrapping_add(1),
                MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Run all pending Microtasks to ensure they run in the proper order.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<isize, i32>(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &(*MINIMUM_CAPACITY.p()).wrapping_add(1),
                &MicrotaskQueue::run_microtasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<isize, i32>(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 2".as_ptr(),
                c"count".as_ptr(),
                &(*MINIMUM_CAPACITY.p()).wrapping_add(2),
                &raw const count,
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_buffer_growth_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestBufferGrowthTest::add_to_registry();
}

impl MicrotaskQueueTestBufferGrowthTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestTestBodyClosure {
    pub count: *mut i32,
}

impl MicrotaskQueueTestBufferGrowthTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"count++".as_ptr(), &0, &{
                let v = *(*this).count;
                *(*this).count = v.wrapping_add(1);
                v
            });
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 {
    pub count: *mut i32,
    pub i: i32,
}

impl MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"count++".as_ptr(),
                &raw const (*this).i,
                &{
                    let v = *(*this).count;
                    *(*this).count = v.wrapping_add(1);
                    v
                },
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 {
    pub count: *mut i32,
}

impl MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<isize, i32>(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity + 1".as_ptr(),
                c"count++".as_ptr(),
                &(*MINIMUM_CAPACITY.p()).wrapping_add(1),
                &{
                    let v = *(*this).count;
                    *(*this).count = v.wrapping_add(1);
                    v
                },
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl MicrotaskQueueTestBufferGrowthTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Check for a buffer growth.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            233,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"BufferGrowth".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        233,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_BUFFER_GROWTH_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestBufferGrowthTestVtable {
            destroy: MicrotaskQueueTestBufferGrowthTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestBufferGrowthTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestBufferGrowthTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestBufferGrowthTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestBufferGrowthTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestBufferGrowthTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestBufferGrowthTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestBufferGrowthTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl Call for MicrotaskQueueTestBufferGrowthTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MicrotaskQueueTestBufferGrowthTestTestBodyClosure::call(this) }
}

impl Call for MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2::call(this) }
}

impl Call for MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3::call(this) }
}

/// Pending Microtasks in MicrotaskQueues are strong roots. Ensure they are
/// visited exactly once.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestVisitRootTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Ensure that the ring buffer has separate in-use region.
        let mut i: i32 = 0;
        while (i as isize) < *MINIMUM_CAPACITY.p() / 2 + 1 {
            MicrotaskQueueTest::enqueue::<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTestVisitRootTestTestBodyClosure_2 { _empty: 0 },
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<isize, i32>(
                &raw mut gtest_ar,
                c"MicrotaskQueue::kMinimumCapacity / 2 + 1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &(*MINIMUM_CAPACITY.p() / 2 + 1),
                &MicrotaskQueue::run_microtasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(VectorObjectTaggedAllocator, expected = VectorObjectTaggedAllocator::new());
        let mut i: i32 = 0;
        while (i as isize) < *MINIMUM_CAPACITY.p() / 2 + 1 {
            let microtask = MicrotaskQueueTest::new_microtask(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTestVisitRootTestTestBodyClosure { _empty: 0 },
            );
            VectorObjectTaggedAllocator::push_back_move_move(
                &raw mut expected,
                TaggedObject::from_tagged_impl(microtask.deref().base.base),
            );
            MicrotaskQueue::enqueue_microtask(
                MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                microtask.deref(),
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_isize_isize(
                &raw mut gtest_ar,
                c"microtask_queue()->start() + microtask_queue()->size()".as_ptr(),
                c"microtask_queue()->capacity()".as_ptr(),
                &MicrotaskQueue::start(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest))
                    .wrapping_add(MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(
                        this as *const MicrotaskQueueTest,
                    ))),
                &MicrotaskQueue::capacity(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(RecordingVisitor, visitor = RecordingVisitor::new());
        MicrotaskQueue::iterate_microtasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            &raw mut visitor as *mut RootVisitor,
        );
        rt::object!(
            actual = VectorObjectTaggedAllocator::construct_copy(RecordingVisitor::visited(&raw const visitor))
        );
        sort::<__wrap_iter<*mut TaggedObject>, *mut TaggedObject, __unwrap_iter_impl<__wrap_iter<*mut TaggedObject>>>(
            VectorObjectTaggedAllocator::begin(&raw mut expected),
            VectorObjectTaggedAllocator::end(&raw mut expected),
        );
        sort::<__wrap_iter<*mut TaggedObject>, *mut TaggedObject, __unwrap_iter_impl<__wrap_iter<*mut TaggedObject>>>(
            VectorObjectTaggedAllocator::begin(actual),
            VectorObjectTaggedAllocator::end(actual),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_vector::<TaggedObject>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"actual".as_ptr(),
                &raw const expected,
                actual,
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_visit_root_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestVisitRootTest::add_to_registry();
}

impl MicrotaskQueueTestVisitRootTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTestTestBodyClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestVisitRootTestTestBodyClosure {
    pub _empty: u8,
}

impl MicrotaskQueueTestVisitRootTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Pending Microtasks in MicrotaskQueues are strong roots. Ensure they are
        // visited exactly once.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            265,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"VisitRoot".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        265,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_VISIT_ROOT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestVisitRootTestVtable {
            destroy: MicrotaskQueueTestVisitRootTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestVisitRootTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestVisitRootTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestVisitRootTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestVisitRootTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestVisitRootTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestVisitRootTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MicrotaskQueueTestVisitRootTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestPromiseHandlerContextTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestPromiseHandlerContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            MicrotasksPolicy::Explicit,
        );
        let v8_context2 = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let v8_context3 = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let v8_context4 = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context2 = DirectHandle::<contexts::Context>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(Local::<Context>::deref(&raw const v8_context2)),
        );
        let context3 = DirectHandle::<contexts::Context>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(Local::<Context>::deref(&raw const v8_context3)),
        );
        let context4 = DirectHandle::<contexts::Context>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(Local::<Context>::deref(&raw const v8_context3)),
        );
        NativeContext::set_microtask_queue(
            contexts::Context::native_context(context2.arrow().arrow().arrow()).arrow(),
            IsolateForPointerCompression::new(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        NativeContext::set_microtask_queue(
            contexts::Context::native_context(context3.arrow().arrow().arrow()).arrow(),
            IsolateForPointerCompression::new(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        NativeContext::set_microtask_queue(
            contexts::Context::native_context(context4.arrow().arrow().arrow()).arrow(),
            IsolateForPointerCompression::new(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        // Create a JSFunction on |context2|
        let handler: DirectHandle<JSFunction>;
        {
            rt::object!(scope = ContextScope::construct(v8_context2));
            handler = DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_function_str(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"()=>{}".as_ptr(),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Tagged<contexts::Context>, Tagged<NativeContext>>(
                    &raw mut gtest_ar,
                    c"*context2".as_ptr(),
                    c"*JSReceiver::GetContextForMicrotask(handler).ToHandleChecked()".as_ptr(),
                    &context2.deref(),
                    &JSReceiver::get_context_for_microtask(DirectHandle::<JSReceiver>::from_direct_handle_js_function(
                        handler,
                    ))
                    .to_handle_checked()
                    .deref(),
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
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            316,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Create a JSProxy on |context3|.
        let proxy: DirectHandle<JSProxy>;
        let revoked_proxy: DirectHandle<JSProxy>;
        {
            rt::object!(scope = ContextScope::construct(v8_context3));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                            &mut v8_object::Object::set(
                                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(
                                    &raw const v8_context3
                                ))),
                                v8_context3,
                                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::new_string(
                                    this as *mut WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                    c"handler".as_ptr()
                                )),
                                Local::<Value>::from_local_function(Utils::to_local_js_function(handler))
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size: 58,
                                _of: std::marker::PhantomData,
                            },
                            325,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"v8_context3->Global() ->Set(v8_context3, NewString(\"handler\"), Utils::ToLocal(handler)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            proxy = DirectHandle::<JSProxy>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_proxy(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"new Proxy(handler, {})".as_ptr(),
            ));
            revoked_proxy = DirectHandle::<JSProxy>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_proxy(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"let {proxy, revoke} = Proxy.revocable(handler, {});revoke();proxy".as_ptr(),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Tagged<contexts::Context>, Tagged<NativeContext>>(
                    &raw mut gtest_ar,
                    c"*context2".as_ptr(),
                    c"*JSReceiver::GetContextForMicrotask(proxy).ToHandleChecked()".as_ptr(),
                    &context2.deref(),
                    &JSReceiver::get_context_for_microtask(DirectHandle::<JSReceiver>::from_direct_handle_js_proxy(
                        proxy,
                    ))
                    .to_handle_checked()
                    .deref(),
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
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            332,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            JSReceiver::get_context_for_microtask(
                                DirectHandle::<JSReceiver>::from_direct_handle_js_proxy(revoked_proxy)
                            )
                            .base
                            .is_null()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size: 58,
                                _of: std::marker::PhantomData,
                            },
                            333,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"JSReceiver::GetContextForMicrotask(revoked_proxy).is_null()".as_ptr(),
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
        }
        // Create a JSBoundFunction on |context4|.
        // Note that its CreationContext and ContextForTaskCancellation is |context2|.
        let bound: DirectHandle<JSBoundFunction>;
        {
            rt::object!(scope = ContextScope::construct(v8_context4));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                            &mut v8_object::Object::set(
                                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(
                                    &raw const v8_context4
                                ))),
                                v8_context4,
                                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::new_string(
                                    this as *mut WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                    c"handler".as_ptr()
                                )),
                                Local::<Value>::from_local_function(Utils::to_local_js_function(handler))
                            )
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size: 58,
                                _of: std::marker::PhantomData,
                            },
                            343,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"v8_context4->Global() ->Set(v8_context4, NewString(\"handler\"), Utils::ToLocal(handler)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            bound = DirectHandle::<JSBoundFunction>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_bound_function(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"handler.bind()".as_ptr(),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Tagged<contexts::Context>, Tagged<NativeContext>>(
                    &raw mut gtest_ar,
                    c"*context2".as_ptr(),
                    c"*JSReceiver::GetContextForMicrotask(bound).ToHandleChecked()".as_ptr(),
                    &context2.deref(),
                    &JSReceiver::get_context_for_microtask(
                        DirectHandle::<JSReceiver>::from_direct_handle_js_bound_function(bound),
                    )
                    .to_handle_checked()
                    .deref(),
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
                            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            346,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Give the objects to the main context.
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"handler".as_ptr(),
            Local::<Value>::from_local_function(Utils::to_local_js_function(handler)),
        );
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"proxy".as_ptr(),
            Local::<Value>::from_local_proxy(Utils::to_local_js_proxy(proxy)),
        );
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"revoked_proxy".as_ptr(),
            Local::<Value>::from_local_proxy(Utils::to_local_js_proxy(revoked_proxy)),
        );
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"bound".as_ptr(),
            Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<
                DirectHandle<JSBoundFunction>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                JSBoundFunction,
            >(bound))),
        );
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>, c"Promise.resolve().then(handler);Promise.reject().catch(proxy);Promise.resolve().then(revoked_proxy);Promise.resolve().then(bound);".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &4,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let microtask1 = DirectHandle::<Microtask>::with_object(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 0),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_promise_fulfill_reaction_job_task(
                        microtask1.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        362,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseFulfillReactionJobTask(*microtask1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<contexts::Context>, Tagged<contexts::Context>>(
                &raw mut gtest_ar,
                c"*context2".as_ptr(),
                c"Cast<PromiseFulfillReactionJobTask>(microtask1)->context()".as_ptr(),
                &context2.deref(),
                &PromiseReactionJobTask::context(
                    cast::<
                        DirectHandle<Microtask>,
                        DirectHandle<PromiseFulfillReactionJobTask>,
                        PromiseFulfillReactionJobTask,
                        Microtask,
                    >(microtask1)
                    .arrow()
                    .arrow()
                    .arrow() as *const PromiseReactionJobTask,
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let microtask2 = DirectHandle::<Microtask>::with_object(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 1),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_promise_reject_reaction_job_task(
                        microtask2.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseRejectReactionJobTask(*microtask2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<contexts::Context>, Tagged<contexts::Context>>(
                &raw mut gtest_ar,
                c"*context2".as_ptr(),
                c"Cast<PromiseRejectReactionJobTask>(microtask2)->context()".as_ptr(),
                &context2.deref(),
                &PromiseReactionJobTask::context(
                    cast::<
                        DirectHandle<Microtask>,
                        DirectHandle<PromiseRejectReactionJobTask>,
                        PromiseRejectReactionJobTask,
                        Microtask,
                    >(microtask2)
                    .arrow()
                    .arrow()
                    .arrow() as *const PromiseReactionJobTask,
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let microtask3 = DirectHandle::<Microtask>::with_object(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 2),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_promise_fulfill_reaction_job_task(
                        microtask3.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        372,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseFulfillReactionJobTask(*microtask3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // |microtask3| corresponds to a PromiseReaction for |revoked_proxy|.
        // As |revoked_proxy| doesn't have a context, the current context should be
        // used as the fallback context.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<NativeContext>, Tagged<contexts::Context>>(
                &raw mut gtest_ar,
                c"*native_context()".as_ptr(),
                c"Cast<PromiseFulfillReactionJobTask>(microtask3)->context()".as_ptr(),
                &WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::native_context(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                )
                .deref(),
                &PromiseReactionJobTask::context(
                    cast::<
                        DirectHandle<Microtask>,
                        DirectHandle<PromiseFulfillReactionJobTask>,
                        PromiseFulfillReactionJobTask,
                        Microtask,
                    >(microtask3)
                    .arrow()
                    .arrow()
                    .arrow() as *const PromiseReactionJobTask,
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let microtask4 = DirectHandle::<Microtask>::with_object(
            MicrotaskQueue::get(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest), 3),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_promise_fulfill_reaction_job_task(
                        microtask4.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        380,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPromiseFulfillReactionJobTask(*microtask4)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<contexts::Context>, Tagged<contexts::Context>>(
                &raw mut gtest_ar,
                c"*context2".as_ptr(),
                c"Cast<PromiseFulfillReactionJobTask>(microtask4)->context()".as_ptr(),
                &context2.deref(),
                &PromiseReactionJobTask::context(
                    cast::<
                        DirectHandle<Microtask>,
                        DirectHandle<PromiseFulfillReactionJobTask>,
                        PromiseFulfillReactionJobTask,
                        Microtask,
                    >(microtask4)
                    .arrow()
                    .arrow()
                    .arrow() as *const PromiseReactionJobTask,
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Context::detach_global(Local::<Context>::arrow(&raw const v8_context4));
        Context::detach_global(Local::<Context>::arrow(&raw const v8_context3));
        Context::detach_global(Local::<Context>::arrow(&raw const v8_context2));
    }
}

pub static MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_promise_handler_context_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestPromiseHandlerContextTest::add_to_registry();
}

impl MicrotaskQueueTestPromiseHandlerContextTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            291,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"PromiseHandlerContext".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        291,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_PROMISE_HANDLER_CONTEXT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestPromiseHandlerContextTestVtable {
            destroy: MicrotaskQueueTestPromiseHandlerContextTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestPromiseHandlerContextTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestPromiseHandlerContextTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestPromiseHandlerContextTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestPromiseHandlerContextTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestPromiseHandlerContextTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestPromiseHandlerContextTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestPromiseHandlerContextTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalEnqueueTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalEnqueueTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Detach MicrotaskQueue from the current context.
        Context::detach_global(Local::<Context>::arrow(
            &WithContextMixinVtable::<WithFinalizationRegistryMixin>::context(
                this as *const WithContextMixinVtable<WithFinalizationRegistryMixin>,
            ),
        ));
        // No microtask should be enqueued after detach_global call.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"Promise.resolve().then(()=>{})".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_enqueue_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalEnqueueTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalEnqueueTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            389,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_Enqueue".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        389,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_ENQUEUE_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalEnqueueTestVtable {
            destroy: MicrotaskQueueTestDetachGlobalEnqueueTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalEnqueueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestDetachGlobalEnqueueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalEnqueueTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestDetachGlobalEnqueueTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalEnqueueTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestDetachGlobalEnqueueTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalEnqueueTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalRunTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalRunTest {
    pub unsafe fn test_body(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            MicrotasksPolicy::Explicit,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        403,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Enqueue microtasks to the current context.
        let ran = DirectHandle::<JSArray>::from_handle(WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js_js_array(this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>, c"var ran = [false, false, false, false];Promise.resolve().then(() => { ran[0] = true; });Promise.reject().catch(() => { ran[1] = true; });ran".as_ptr()));
        let function = DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixin::<
            WithContextMixinVtable<WithFinalizationRegistryMixin>,
        >::run_js_js_function_str(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"(function() { ran[2] = true; })".as_ptr(),
        ));
        let callable = Factory::new_callable_task(
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::factory(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
            DirectHandle::<JSReceiver>::from_direct_handle_js_function(function),
            Utils::open_direct_handle_context(Local::<Context>::deref(&WithContextMixinVtable::<
                WithFinalizationRegistryMixin,
            >::context(
                this as *const WithContextMixinVtable<WithFinalizationRegistryMixin>,
            ))),
        );
        MicrotaskQueue::enqueue_microtask(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            <Tagged<Microtask>>::from_tagged::<CallableTask>(callable.deref()),
        );
        // The handler should not run at this point.
        let num_expected_tasks: i32 = 3;
        for i in 0..num_expected_tasks {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ =
                        AssertionResultExpectation {
                            assertion_result:
                                AssertionResult::from_bool(
                                    is_false_object(
                                        Object::get_element(
                                            WithInternalIsolateMixin::<
                                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                            >::isolate(
                                                this as *const WithInternalIsolateMixin<
                                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                                >
                                            ),
                                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(ran),
                                            i as u32
                                        )
                                        .to_handle_checked()
                                        .deref_object()
                                    )
                                ),
                            expected_result: true
                        }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size: 58,
                                _of: std::marker::PhantomData,
                            },
                            422,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsFalse(*Object::GetElement(isolate(), ran, i).ToHandleChecked())".as_ptr(),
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
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"kNumExpectedTasks".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &raw const num_expected_tasks,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        424,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Detach MicrotaskQueue from the current context.
        Context::detach_global(Local::<Context>::arrow(
            &WithContextMixinVtable::<WithFinalizationRegistryMixin>::context(
                this as *const WithContextMixinVtable<WithFinalizationRegistryMixin>,
            ),
        ));
        // run_microtasks processes pending Microtasks, but Microtasks that are
        // associated to a detached context should be cancelled and should not take
        // effect.
        MicrotaskQueue::run_microtasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        433,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..num_expected_tasks {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ =
                        AssertionResultExpectation {
                            assertion_result:
                                AssertionResult::from_bool(
                                    is_false_object(
                                        Object::get_element(
                                            WithInternalIsolateMixin::<
                                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                            >::isolate(
                                                this as *const WithInternalIsolateMixin<
                                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                                >
                                            ),
                                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(ran),
                                            i as u32
                                        )
                                        .to_handle_checked()
                                        .deref_object()
                                    )
                                ),
                            expected_result: true
                        }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                __size: 58,
                                _of: std::marker::PhantomData,
                            },
                            436,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsFalse(*Object::GetElement(isolate(), ran, i).ToHandleChecked())".as_ptr(),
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
        }
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_run_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalRunTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalRunTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            401,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_Run".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        401,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RUN_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalRunTestVtable {
            destroy: MicrotaskQueueTestDetachGlobalRunTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalRunTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestDetachGlobalRunTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalRunTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestDetachGlobalRunTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalRunTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestDetachGlobalRunTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalRunTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            MicrotasksPolicy::Explicit,
        );
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"var resolve;var promise = new Promise(r => { resolve = r; });promise.then(() => {});resolve({});"
                .as_ptr(),
        );
        // A PromiseResolveThenableJobTask is pending in the MicrotaskQueue.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Detach MicrotaskQueue from the current context.
        Context::detach_global(Local::<Context>::arrow(
            &WithContextMixinVtable::<WithFinalizationRegistryMixin>::context(
                this as *const WithContextMixinVtable<WithFinalizationRegistryMixin>,
            ),
        ));
        // run_microtasks processes the pending Microtask, but Microtasks that are
        // associated to a detached context should be cancelled and should not take
        // effect.
        // As PromiseResolveThenableJobTask queues another task for resolution,
        // the return value is 2 if it ran.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::run_microtasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        459,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        460,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_GTEST_REGISTERING_DUMMY:
    rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_promise_resolve_thenable_job_task_test_gtest_registering_dummy()
{
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            440,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_PromiseResolveThenableJobTask".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        440,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_PROMISE_RESOLVE_THENABLE_JOB_TASK_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTestVtable {
            destroy: MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                        base.base_with_param_interface
                    ),
                )
                    as *mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest)
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                        base.base_with_param_interface
                    ),
                )
                    as *mut MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalPromiseResolveThenableJobTaskTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest {
    pub unsafe fn test_body(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            MicrotasksPolicy::Explicit,
        );
        let result = DirectHandle::<JSArray>::from_handle(WithInternalIsolateMixin::<
            WithContextMixinVtable<WithFinalizationRegistryMixin>,
        >::run_js_js_array(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"let result = [false];result".as_ptr(),
        ));
        let then = DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixin::<
            WithContextMixinVtable<WithFinalizationRegistryMixin>,
        >::run_js_js_function_str(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"() => { result[0] = true; }".as_ptr(),
        ));
        let stale_promise: DirectHandle<JSPromise>;
        {
            // Create a context with its own microtask queue.
            rt::object!(
                sub_microtask_queue =
                    BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::construct_microtask_queue(
                        MicrotaskQueue::make(WithInternalIsolateMixin::<
                            WithContextMixinVtable<WithFinalizationRegistryMixin>,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                            >
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_62_VALUE.p() })
                    )
            );
            MicrotaskQueue::set_microtasks_policy(
                BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(sub_microtask_queue),
                MicrotasksPolicy::Explicit,
            );
            let sub_context = Context::make(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                /* extensions= */ std::ptr::null_mut::<ExtensionConfiguration>(),
                /* global_template= */ MaybeLocal::<ObjectTemplate>::new(),
                /* global_object= */ MaybeLocal::<Value>::new(),
                /* internal_fields_deserializer= */
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                get_raw(sub_microtask_queue) as *mut v8_microtask_queue::MicrotaskQueue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::object!(scope = ContextScope::construct(sub_context));
                check!(Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const sub_context))), sub_context, Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"then".as_ptr())), Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<DirectHandle<JSFunction>, DirectHandle<JSReceiver>, JSReceiver, JSFunction>(then))))), c"sub_context->Global() ->Set(sub_context, NewString(\"then\"), Utils::ToLocal(Cast<JSReceiver>(then))) .FromJust()");
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                494,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(
                            sub_microtask_queue,
                        )),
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                495,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result:
                                AssertionResult::from_bool(
                                    is_false_object(
                                        Object::get_element(
                                            WithInternalIsolateMixin::<
                                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                            >::isolate(
                                                this as *const WithInternalIsolateMixin<
                                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                                >
                                            ),
                                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                                            0
                                        )
                                        .to_handle_checked()
                                        .deref_object()
                                    )
                                ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    __size: 58,
                                    _of: std::marker::PhantomData,
                                },
                                497,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())"
                                            .as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                        return;
                    }
                }
                // With a regular thenable, a microtask is queued on the sub-context.
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js_js_promise(
                    this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    c"Promise.resolve({ then: cb => cb(1) })".as_ptr(),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                501,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(
                            sub_microtask_queue,
                        )),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                502,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result:
                                AssertionResult::from_bool(
                                    is_false_object(
                                        Object::get_element(
                                            WithInternalIsolateMixin::<
                                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                            >::isolate(
                                                this as *const WithInternalIsolateMixin<
                                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                                >
                                            ),
                                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                                            0
                                        )
                                        .to_handle_checked()
                                        .deref_object()
                                    )
                                ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    __size: 58,
                                    _of: std::marker::PhantomData,
                                },
                                504,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())"
                                            .as_ptr(),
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
                // But when the `then` method comes from another context, a microtask is
                // instead queued on the main context.
                stale_promise = DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                >::run_js_js_promise(
                    this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    c"Promise.resolve({ then })".as_ptr(),
                ));
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                509,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(
                            sub_microtask_queue,
                        )),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                510,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result:
                                AssertionResult::from_bool(
                                    is_false_object(
                                        Object::get_element(
                                            WithInternalIsolateMixin::<
                                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                            >::isolate(
                                                this as *const WithInternalIsolateMixin<
                                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                                >
                                            ),
                                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                                            0
                                        )
                                        .to_handle_checked()
                                        .deref_object()
                                    )
                                ),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    __size: 58,
                                    _of: std::marker::PhantomData,
                                },
                                512,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())"
                                            .as_ptr(),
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
            }
            Context::detach_global(Local::<Context>::arrow(&raw const sub_context));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &1,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_false_object(
                        Object::get_element(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                            0
                        )
                        .to_handle_checked()
                        .deref_object()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        520,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"microtask_queue()->RunMicrotasks(isolate())".as_ptr(),
                &1,
                &MicrotaskQueue::run_microtasks(
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
                    WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                        this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    ),
                ),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        522,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"microtask_queue()->size()".as_ptr(),
                &0,
                &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_true_object(
                        Object::get_element(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                            0
                        )
                        .to_handle_checked()
                        .deref_object()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        525,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsTrue(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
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
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_resolve_thenable_foreign_then_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            463,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_ResolveThenableForeignThen".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        463,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_FOREIGN_THEN_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTestVtable {
            destroy: MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                    base.base_with_param_interface
                ))
                    as *mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest)
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                    base.base_with_param_interface
                ))
                    as *mut MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalResolveThenableForeignThenTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest {
    pub unsafe fn test_body(this: *mut Self) {
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            MicrotasksPolicy::Explicit,
        );
        // A native promise object built in the main context.
        let resolution = DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
            WithContextMixinVtable<WithFinalizationRegistryMixin>,
        >::run_js_js_promise(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"Promise.resolve(true)".as_ptr(),
        ));
        {
            // Create a context with its own microtask queue.
            rt::object!(
                sub_microtask_queue =
                    BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::construct_microtask_queue(
                        MicrotaskQueue::make(WithInternalIsolateMixin::<
                            WithContextMixinVtable<WithFinalizationRegistryMixin>,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithContextMixinVtable<WithFinalizationRegistryMixin>,
                            >
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_240_VALUE.p() })
                    )
            );
            MicrotaskQueue::set_microtasks_policy(
                BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(sub_microtask_queue),
                MicrotasksPolicy::Explicit,
            );
            let sub_context = Context::make(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                /* extensions= */ std::ptr::null_mut::<ExtensionConfiguration>(),
                /* global_template= */ MaybeLocal::<ObjectTemplate>::new(),
                /* global_object= */ MaybeLocal::<Value>::new(),
                /* internal_fields_deserializer= */
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                get_raw(sub_microtask_queue) as *mut v8_microtask_queue::MicrotaskQueue,
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::object!(scope = ContextScope::construct(sub_context));
                check!(Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const sub_context))), sub_context, Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"resolution".as_ptr())), Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<DirectHandle<JSPromise>, DirectHandle<JSReceiver>, JSReceiver, JSPromise>(resolution))))), c"sub_context->Global() ->Set(sub_context, NewString(\"resolution\"), Utils::ToLocal(Cast<JSReceiver>(resolution))) .FromJust()");
                // A native promise object built in the sub-context.
                let sub_resolution = DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                >::run_js_js_promise(
                    this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    c"Promise.resolve(true)".as_ptr(),
                ));
                check!(Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const sub_context))), sub_context, Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"sub_resolution".as_ptr())), Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<DirectHandle<JSPromise>, DirectHandle<JSReceiver>, JSReceiver, JSPromise>(sub_resolution))))), c"sub_context->Global() ->Set(sub_context, NewString(\"sub_resolution\"), Utils::ToLocal(Cast<JSReceiver>(sub_resolution))) .FromJust()");
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                564,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(
                            sub_microtask_queue,
                        )),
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                565,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                // With a resolution from the sub-context, a microtask is enqueued on the
                // sub-context.
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js_js_promise(
                    this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    c"(async () => { await sub_resolution; })()".as_ptr(),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &0,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                570,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(
                            sub_microtask_queue,
                        )),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                571,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                // But when the resolution comes from the main context, a microtask is
                // enqueued on the main context.
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js_js_promise(
                    this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                    c"(async () => { await resolution; })()".as_ptr(),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"microtask_queue()->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                576,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, isize>(
                        &raw mut gtest_ar,
                        c"1".as_ptr(),
                        c"sub_microtask_queue->size()".as_ptr(),
                        &1,
                        &MicrotaskQueue::size(BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::arrow(
                            sub_microtask_queue,
                        )),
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
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                577,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            Context::detach_global(Local::<Context>::arrow(&raw const sub_context));
        }
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_resolve_thenable_native_then_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            528,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_ResolveThenableNativeThen".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        528,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_RESOLVE_THENABLE_NATIVE_THEN_TEST_VTABLE.0.1.slots
                as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTestVtable {
            destroy: MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                    base.base_with_param_interface
                ))
                    as *mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest)
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest::destroy((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                    base.base_with_param_interface
                ))
                    as *mut MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    MicrotaskQueueTestDetachGlobalResolveThenableNativeThenTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalHandlerContextTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalHandlerContextTest {
    pub unsafe fn test_body(this: *mut Self) {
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

        let results = DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(
            Isolate::factory(
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                ),
            ),
        ));
        // These belong to a stale Context.
        let mut sub_context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let stale_resolved_promise: DirectHandle<JSPromise>;
        let stale_rejected_promise: DirectHandle<JSPromise>;
        let stale_handler: DirectHandle<JSReceiver>;
        {
            rt::object!(scope = ContextScope::construct(sub_context));
            stale_resolved_promise = DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_promise(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"Promise.resolve()".as_ptr(),
            ));
            stale_rejected_promise = DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_promise(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"Promise.reject()".as_ptr(),
            ));
            stale_handler = DirectHandle::<JSReceiver>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_receiver(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"(results, label) => {  results[label] = true;}".as_ptr(),
            ));
        }
        // detach_global() cancels all microtasks associated to the context.
        Context::detach_global(Local::<Context>::arrow(&raw const sub_context));
        IndirectHandleBase::clear(&raw mut sub_context.base.base);
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"results".as_ptr(),
            Local::<Value>::from_local_object(Utils::to_local_js_receiver(results)),
        );
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"stale_resolved_promise".as_ptr(),
            Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<
                DirectHandle<JSPromise>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                JSPromise,
            >(stale_resolved_promise))),
        );
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"stale_rejected_promise".as_ptr(),
            Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<
                DirectHandle<JSPromise>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                JSPromise,
            >(stale_rejected_promise))),
        );
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"stale_handler".as_ptr(),
            Local::<Value>::from_local_object(Utils::to_local_js_receiver(stale_handler)),
        );
        // Set valid handlers to stale promises.
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"stale_resolved_promise.then(() => {  results['stale_resolved_promise'] = true;})".as_ptr(),
        );
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"stale_rejected_promise.catch(() => {  results['stale_rejected_promise'] = true;})".as_ptr(),
        );
        MicrotaskQueue::run_microtasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut JSReceiver::has_property_isolate(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            results,
                            MicrotaskQueueTest::name_from_chars::<23>(
                                this as *mut MicrotaskQueueTest,
                                rt::literal(b"stale_resolved_promise\0")
                            )
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        641,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_resolved_promise\")) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut JSReceiver::has_property_isolate(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            results,
                            MicrotaskQueueTest::name_from_chars::<23>(
                                this as *mut MicrotaskQueueTest,
                                rt::literal(b"stale_rejected_promise\0")
                            )
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        644,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_rejected_promise\")) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Set stale handlers to valid promises.
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"Promise.resolve(    stale_handler.bind(null, results, 'stale_handler_resolve'))".as_ptr(),
        );
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"Promise.reject(    stale_handler.bind(null, results, 'stale_handler_reject'))".as_ptr(),
        );
        MicrotaskQueue::run_microtasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut JSReceiver::has_property_isolate(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            results,
                            MicrotaskQueueTest::name_from_chars::<22>(
                                this as *mut MicrotaskQueueTest,
                                rt::literal(b"stale_handler_resolve\0")
                            )
                        )
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        656,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_handler_resolve\")) .FromJust()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut JSReceiver::has_property_isolate(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            results,
                            MicrotaskQueueTest::name_from_chars::<21>(
                                this as *mut MicrotaskQueueTest,
                                rt::literal(b"stale_handler_reject\0")
                            )
                        )
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        659,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"JSReceiver::HasProperty(isolate(), results, NameFromChars(\"stale_handler_reject\")) .FromJust()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_handler_context_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalHandlerContextTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalHandlerContextTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            584,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_HandlerContext".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        584,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_HANDLER_CONTEXT_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MicrotaskQueueTestDetachGlobalHandlerContextTestVtable {
                destroy: MicrotaskQueueTestDetachGlobalHandlerContextTest::destroy,
                delete: |p0| unsafe {
                    MicrotaskQueueTestDetachGlobalHandlerContextTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
                tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
                test_body: MicrotaskQueueTestDetachGlobalHandlerContextTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                MicrotaskQueueTestDetachGlobalHandlerContextTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<MicrotaskQueueTestConfig> {
                destroy: |p0| unsafe {
                    MicrotaskQueueTestDetachGlobalHandlerContextTest::destroy((p0 as *mut u8).sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalHandlerContextTest,
                        base.base_with_param_interface
                    ))
                        as *mut MicrotaskQueueTestDetachGlobalHandlerContextTest)
                },
                delete: |p0| unsafe {
                    MicrotaskQueueTestDetachGlobalHandlerContextTest::destroy((p0 as *mut u8).sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalHandlerContextTest,
                        base.base_with_param_interface
                    ))
                        as *mut MicrotaskQueueTestDetachGlobalHandlerContextTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalHandlerContextTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalChainTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut sub_context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let stale_rejected_promise: DirectHandle<JSPromise> = {
            rt::object!(scope = ContextScope::construct(sub_context));
            DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_promise(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"Promise.reject()".as_ptr(),
            ))
        };
        Context::detach_global(Local::<Context>::arrow(&raw const sub_context));
        IndirectHandleBase::clear(&raw mut sub_context.base.base);
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"stale_rejected_promise".as_ptr(),
            Local::<Value>::from_local_object(Utils::to_local_js_receiver(cast::<
                DirectHandle<JSPromise>,
                DirectHandle<JSReceiver>,
                JSReceiver,
                JSPromise,
            >(stale_rejected_promise))),
        );
        let result = DirectHandle::<JSArray>::from_handle(WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js_js_array(this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>, c"let result = [false];stale_rejected_promise  .then(() => {})  .catch(() => {    result[0] = true;  });result".as_ptr()));
        MicrotaskQueue::run_microtasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_true_object(
                        Object::get_element(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                            0
                        )
                        .to_handle_checked()
                        .deref_object()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        685,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsTrue(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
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
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_chain_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalChainTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalChainTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            662,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_Chain".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        662,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_CHAIN_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestDetachGlobalChainTestVtable {
            destroy: MicrotaskQueueTestDetachGlobalChainTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalChainTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestDetachGlobalChainTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalChainTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestDetachGlobalChainTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestDetachGlobalChainTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestDetachGlobalChainTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestDetachGlobalChainTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestDetachGlobalInactiveHandlerTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestDetachGlobalInactiveHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut sub_context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        NativeContext::set_microtask_queue(
            contexts::Context::native_context(
                Utils::open_direct_handle_context(Local::<Context>::deref(&raw const sub_context))
                    .arrow()
                    .arrow()
                    .arrow() as *const contexts::Context,
            )
            .arrow(),
            IsolateForPointerCompression::new(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            )),
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
        );
        let result: DirectHandle<JSArray>;
        let stale_handler: DirectHandle<JSFunction>;
        let stale_promise: DirectHandle<JSPromise>;
        {
            rt::object!(scope = ContextScope::construct(sub_context));
            result = DirectHandle::<JSArray>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_array(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"var result = [false, false]; result".as_ptr(),
            ));
            stale_handler = DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_function_str(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"() => { result[0] = true; }".as_ptr(),
            ));
            stale_promise = DirectHandle::<JSPromise>::from_handle(WithInternalIsolateMixin::<
                WithContextMixinVtable<WithFinalizationRegistryMixin>,
            >::run_js_js_promise(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"var stale_promise = new Promise(()=>{});stale_promise".as_ptr(),
            ));
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
                this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                c"stale_promise.then(() => { result [1] = true; });".as_ptr(),
            );
        }
        Context::detach_global(Local::<Context>::arrow(&raw const sub_context));
        IndirectHandleBase::clear(&raw mut sub_context.base.base);
        // The context of |stale_handler| and |stale_promise| is detached at this
        // point.
        // Ensure that resolution handling for |stale_handler| is cancelled without
        // crash. Also, the resolution of |stale_promise| is also cancelled.

        WithContextMixinVtable::<WithFinalizationRegistryMixin>::set_global_property(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
            c"stale_handler".as_ptr(),
            Local::<Value>::from_local_function(Utils::to_local_js_function(stale_handler)),
        );
        WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::run_js(
            this as *mut WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            c"%EnqueueMicrotask(stale_handler)".as_ptr(),
        );
        JSPromise::fulfill(
            stale_promise,
            DirectHandle::<Object>::from_direct_handle_undefined_read_only(direct_handle_tagged::<
                TaggedUndefinedReadOnly,
                ReadOnly<Undefined>,
            >(
                ReadOnlyRoots::from_isolate(WithInternalIsolateMixin::<
                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                ))
                .undefined_value(),
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                ),
            )),
        );
        MicrotaskQueue::run_microtasks(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_false_object(
                        Object::get_element(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                            0
                        )
                        .to_handle_checked()
                        .deref_object()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        723,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsFalse(*Object::GetElement(isolate(), result, 0).ToHandleChecked())".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_false_object(
                        Object::get_element(
                            WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                                >
                            ),
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(result),
                            1
                        )
                        .to_handle_checked()
                        .deref_object()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        725,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsFalse(*Object::GetElement(isolate(), result, 1).ToHandleChecked())".as_ptr(),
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
    }
}

pub static MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_detach_global_inactive_handler_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestDetachGlobalInactiveHandlerTest::add_to_registry();
}

impl MicrotaskQueueTestDetachGlobalInactiveHandlerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            688,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"DetachGlobal_InactiveHandler".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        688,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_DETACH_GLOBAL_INACTIVE_HANDLER_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MicrotaskQueueTestDetachGlobalInactiveHandlerTestVtable {
                destroy: MicrotaskQueueTestDetachGlobalInactiveHandlerTest::destroy,
                delete: |p0| unsafe {
                    MicrotaskQueueTestDetachGlobalInactiveHandlerTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
                tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
                test_body: MicrotaskQueueTestDetachGlobalInactiveHandlerTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface::<MicrotaskQueueTestConfig> {
                destroy: |p0| unsafe {
                    MicrotaskQueueTestDetachGlobalInactiveHandlerTest::destroy((p0 as *mut u8).sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
                        base.base_with_param_interface
                    ))
                        as *mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest)
                },
                delete: |p0| unsafe {
                    MicrotaskQueueTestDetachGlobalInactiveHandlerTest::destroy((p0 as *mut u8).sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
                        base.base_with_param_interface
                    ))
                        as *mut MicrotaskQueueTestDetachGlobalInactiveHandlerTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        MicrotaskQueueTestDetachGlobalInactiveHandlerTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestMicrotasksScopeTest {
    pub base: MicrotaskQueueTest,
}

impl MicrotaskQueueTestMicrotasksScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<MicrotaskQueue>(
                &raw mut gtest_ar,
                c"isolate()->default_microtask_queue()".as_ptr(),
                c"microtask_queue()".as_ptr(),
                &Isolate::default_microtask_queue(WithInternalIsolateMixin::<
                    WithContextMixinVtable<WithFinalizationRegistryMixin>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
                )),
                &MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        MicrotaskQueue::set_microtasks_policy(
            MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest),
            MicrotasksPolicy::Scoped,
        );
        let mut ran = false;
        {
            rt::object!(
                scope = MicrotasksScope::construct_with_v8_isolate(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                    ),
                    MicrotaskQueueTest::microtask_queue(this as *const MicrotaskQueueTest)
                        as *mut v8_microtask_queue::MicrotaskQueue,
                    MicrotasksScopeType::RunMicrotasks
                )
            );
            MicrotaskQueueTest::enqueue::<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>(
                this as *mut MicrotaskQueueTest,
                &mut MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure { ran: &raw mut ran },
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ran),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        741,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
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
    }
}

pub static MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_microtask_queue_test_microtasks_scope_test_gtest_registering_dummy() {
    *MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_GTEST_REGISTERING_DUMMY.p() =
        MicrotaskQueueTestMicrotasksScopeTest::add_to_registry();
}

impl MicrotaskQueueTestMicrotasksScopeTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MicrotaskQueueTest::destroy(this as *mut MicrotaskQueueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure {
    pub ran: *mut bool,
}

impl MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*(*this).ran),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        737,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ran".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *(*this).ran = true;
    }
}

impl MicrotaskQueueTestMicrotasksScopeTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"MicrotaskQueueTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            728,
                        );
                        t_2.live()
                    },
                ),
                c"MicrotaskQueueTest".as_ptr(),
                c"MicrotasksScope".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>>())
                        as *mut TestMetaFactoryVtable<Self, MicrotaskQueueTestConfig>,
                    TestMetaFactoryVtable::<Self, MicrotaskQueueTestConfig>::new(),
                ) as *mut TestMetaFactoryBase<MicrotaskQueueTestConfig>,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        728,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MicrotaskQueueTest::construct(this as *mut MicrotaskQueueTest);
        *(this as *mut *const rt::Table) =
            &raw const MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const MICROTASK_QUEUE_TEST_MICROTASKS_SCOPE_TEST_VTABLE.0.1.slots as *const rt::Table;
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
    rt::VTable<WithParamInterface<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MicrotaskQueueTestMicrotasksScopeTestVtable {
            destroy: MicrotaskQueueTestMicrotasksScopeTest::destroy,
            delete: |p0| unsafe {
                MicrotaskQueueTestMicrotasksScopeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { MicrotaskQueueTest::set_up(p0 as *mut MicrotaskQueueTest) },
            tear_down: |p0| unsafe { MicrotaskQueueTest::tear_down(p0 as *mut MicrotaskQueueTest) },
            test_body: MicrotaskQueueTestMicrotasksScopeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<MicrotaskQueueTestConfig> {
            destroy: |p0| unsafe {
                MicrotaskQueueTestMicrotasksScopeTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestMicrotasksScopeTest,
                )
            },
            delete: |p0| unsafe {
                MicrotaskQueueTestMicrotasksScopeTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface))
                        as *mut MicrotaskQueueTestMicrotasksScopeTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(MicrotaskQueueTestMicrotasksScopeTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl Call for MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure::call(this) }
}

pub unsafe fn gtest_microtask_queue_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<MicrotaskQueueTestConfig>,
) {
    if always_false() {
        test_not_empty::<GtestMicrotaskQueueTestEvalGenerateNameClosure_2>(
            &GtestMicrotaskQueueTestEvalGenerateNameClosure_2 { _empty: 0 },
        );
        make_tuple::<
            ValueArray_3<MicrotaskQueueTestConfig>,
            *mut GtestMicrotaskQueueTestEvalGenerateNameClosure,
            TupleGtestMicrotaskQueueTestEvalGenerateNameClosure,
            ValueArray_3<MicrotaskQueueTestConfig>,
            GtestMicrotaskQueueTestEvalGenerateNameClosure,
        >(
            values_4::<MicrotaskQueueTestConfig>(
                MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: false },
                MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: true },
                MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: false },
                MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: true },
            ),
            &mut GtestMicrotaskQueueTestEvalGenerateNameClosure { _empty: 0 },
        );
    }
    GtestMicrotaskQueueTestEvalGenerateNameClosure_3::call(
        ret,
        &GtestMicrotaskQueueTestEvalGenerateNameClosure_3 { _empty: 0 },
        info,
    );
}

pub unsafe fn gtest_microtask_queue_test_eval_generator_(ret: *mut ParamGenerator<MicrotaskQueueTestConfig>) {
    ValueArray_3::<MicrotaskQueueTestConfig>::to_microtask_queue_test_config_param_generator(
        ret,
        &values_4::<MicrotaskQueueTestConfig>(
            MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: false },
            MicrotaskQueueTestConfig { runtime_promise_hook: false, callback_v8_data: true },
            MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: false },
            MicrotaskQueueTestConfig { runtime_promise_hook: true, callback_v8_data: true },
        ),
    );
}

pub static GTEST_MICROTASK_QUEUE_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_microtask_queue_test_dummy() {
    *GTEST_MICROTASK_QUEUE_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoVtable::<MicrotaskQueueTest, MicrotaskQueueTestConfig>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_microtask_queue_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"MicrotaskQueueTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        756,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_microtask_queue_test_eval_generator_),
            Some(gtest_microtask_queue_test_eval_generate_name_),
            c"../../test/unittests/execution/microtask-queue-unittest.cc".as_ptr(),
            756,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestMicrotaskQueueTestEvalGenerateNameClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestMicrotaskQueueTestEvalGenerateNameClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GtestMicrotaskQueueTestEvalGenerateNameClosure_3 {
    pub _empty: u8,
}

impl GtestMicrotaskQueueTestEvalGenerateNameClosure_3 {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        info: *const TestParamInfo<MicrotaskQueueTestConfig>,
    ) {
        <basic_string<i8>>::construct_with_s(
            ret,
            if (*info).param.runtime_promise_hook { rt::literal(b"runtime\0") } else { rt::literal(b"builtin\0") }
                as *const i8,
            rt::zeroed!(allocator<i8>),
        );
        let _name = rt::guard(ret);
        <basic_string<i8>>::add_assign_2(ret, c"_".as_ptr());
        <basic_string<i8>>::add_assign_2(
            ret,
            if (*info).param.callback_v8_data { rt::literal(b"v8data\0") } else { rt::literal(b"rawptr\0") }
                as *const i8,
        );
        core::mem::forget(_name);
        return;
    }
}
