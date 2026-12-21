// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-inl.h, src/api/api.cc, src/api/api.h
// What libv8.so has in another form than src/api/api.rs, or alone.

use super::*;
use crate::imports::LINE_OFFSET_NOT_FOUND;
use crate::include::v8_context::DeepFreezeDelegateVtable;
use crate::include::v8_microtask_queue::MicrotaskQueueVtable;
use crate::include::v8_platform::{AllocatorVtable, PlatformVtable, TaskRunner, TaskRunnerVtable, TracingControllerVtable};
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};
use crate::include::v8_profiler::{EmbedderGraphVtable, OutputStreamVtable};
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;
use crate::lib::functional::{function_11_2, function_14_2, function_15_2};
use crate::src::base::logging::unreachable;

pub unsafe extern "C" fn invoke_accessor_getter_callback_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    invoke_accessor_getter_callback(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn invoke_named_interceptor_getter_callback_c(
    p0: u64,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    invoke_named_interceptor_getter_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe extern "C" fn invoke_named_interceptor_setter_callback_c(
    p0: u64,
    p1: u64,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    invoke_named_interceptor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe extern "C" fn invoke_function_callback_generic_c(p0: *const FunctionCallbackInfo<Value>) {
    invoke_function_callback_generic(Ptr::new(p0))
}

pub unsafe extern "C" fn invoke_function_callback_optimized_c(p0: *const FunctionCallbackInfo<Value>) {
    invoke_function_callback_optimized(Ptr::new(p0))
}

#[inline]
pub unsafe fn to_c_data_api_access_check_callback_tag(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(u64, u64, u64) -> bool> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, u64, u64) -> bool>>(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ API_ACCESS_CHECK_CALLBACK_TAG }>(IsolateForSandbox::from_isolate(
                isolate,
            )),
    )
}

#[inline]
pub unsafe fn to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(u64) -> isize> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64) -> isize>>(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG }>(
                IsolateForSandbox::from_isolate(isolate),
            ),
    )
}

#[inline]
pub unsafe fn to_c_data(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>>(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }>(
                IsolateForSandbox::from_isolate(isolate),
            ),
    )
}

#[inline]
pub unsafe fn to_c_data_microtask_callback_tag(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(u64)> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64)>>(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ MICROTASK_CALLBACK_TAG }>(IsolateForSandbox::from_isolate(isolate)),
    )
}

#[inline]
pub unsafe fn to_c_data_message_listener_tag(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(u64, u64)> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, u64)>>(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ MESSAGE_LISTENER_TAG }>(IsolateForSandbox::from_isolate(isolate)),
    )
}

#[inline]
pub unsafe fn to_c_data_microtask_callback_tag_2(
    isolate: Ptr<Isolate>,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(*mut rt::c_void)> {
    if obj.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(
        cast::<Foreign, Object, _, Tagged<Foreign>>(obj)
            .foreign_address_with_isolate::<{ MICROTASK_CALLBACK_TAG }>(IsolateForSandbox::from_isolate(isolate)),
    )
}

#[inline]
pub unsafe fn from_c_data(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(
        isolate
            .factory()
            .new_foreign::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }>(rt::fn_address(obj), AllocationType::Young),
    )
}

#[inline]
pub unsafe fn from_c_data_api_access_check_callback_tag(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe extern "C" fn(u64, u64, u64) -> bool>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(
        isolate.factory().new_foreign::<{ API_ACCESS_CHECK_CALLBACK_TAG }>(rt::fn_address(obj), AllocationType::Young),
    )
}

#[inline]
pub unsafe fn from_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe extern "C" fn(u64) -> isize>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(isolate.factory().new_foreign::<{
        API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG
    }>(rt::fn_address(obj), AllocationType::Young))
}

#[inline]
pub unsafe fn from_c_data_message_listener_tag(
    isolate: Ptr<Isolate>,
    obj: Option<unsafe extern "C" fn(u64, u64)>,
) -> DirectHandleSmiForeign {
    if obj.is_none() {
        return DirectHandleSmiForeign::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
    }
    DirectHandleSmiForeign::from_handle_foreign(
        isolate.factory().new_foreign::<{ MESSAGE_LISTENER_TAG }>(rt::fn_address(obj), AllocationType::Young),
    )
}

pub unsafe fn to_external_pointer_tag_for_cxx(i0: usize) -> usize {
    let r = to_external_pointer_tag(i0 as u16);
    r as usize
}

pub static G_OOM_ERROR_CALLBACK: rt::Global<Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>> =
    rt::Global::new(None);

impl Utils {
    #[inline(never)]
    pub unsafe fn report_api_failure(location: Ptr<i8>, message: Ptr<i8>) {
        let i_isolate = Isolate::try_get_current();
        let mut callback: Option<unsafe extern "C" fn(*const i8, *const i8)> = None;
        if !i_isolate.is_null() {
            callback = i_isolate.exception_behavior();
        }
        if callback.is_none() {
            OS::print_error(c"\n#\n# Fatal error in %s\n# %s\n#\n\n".p(), rt::va!(location, message));
            OS::abort();
        } else {
            rt::known(callback)(location.raw(), message.raw());
        }
        i_isolate.signal_fatal_error();
    }
}

pub unsafe fn v8_set_snapshot_data_blob_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_snapshot_data_blob(Ptr::new(i0 as *mut StartupData));
    0
}

impl ArrayBufferAllocator {
    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.allocator.cast::<Ptr<AllocatorVtable>>()).allocate)(self.allocator.raw(), length))
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate)(self.p().raw(), length))
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        ((*self.allocator.cast::<Ptr<AllocatorVtable>>()).free)(self.allocator.raw(), data.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut ArrayBufferAllocator),
    pub delete: unsafe extern "C" fn(*mut ArrayBufferAllocator),
    pub allocate: unsafe extern "C" fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut ArrayBufferAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const ArrayBufferAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut ArrayBufferAllocator) -> *mut PageAllocator,
}

unsafe extern "C" fn array_buffer_allocator_vtable_destroy(p0: *mut ArrayBufferAllocator) { (*p0).destroy() }

unsafe extern "C" fn array_buffer_allocator_vtable_delete(p0: *mut ArrayBufferAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn array_buffer_allocator_vtable_allocate(
    p0: *mut ArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate(p1).raw()
}

unsafe extern "C" fn array_buffer_allocator_vtable_allocate_uninitialized(
    p0: *mut ArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized(p1).raw()
}

unsafe extern "C" fn array_buffer_allocator_vtable_free(p0: *mut ArrayBufferAllocator, p1: *mut rt::c_void, p2: usize) {
    (*p0).free(Ptr::new(p1), p2)
}

unsafe extern "C" fn array_buffer_allocator_vtable_max_allocation_size(p0: *const ArrayBufferAllocator) -> usize {
    Ptr::new(p0 as *mut v8_array_buffer::ArrayBufferAllocator).max_allocation_size()
}

unsafe extern "C" fn array_buffer_allocator_vtable_get_page_allocator(
    p0: *mut ArrayBufferAllocator,
) -> *mut PageAllocator {
    let p_ = (*p0).get_page_allocator();
    p_.raw()
}

pub static ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ArrayBufferAllocatorVtable {
            destroy: array_buffer_allocator_vtable_destroy,
            delete: array_buffer_allocator_vtable_delete,
            allocate: array_buffer_allocator_vtable_allocate,
            allocate_uninitialized: array_buffer_allocator_vtable_allocate_uninitialized,
            free: array_buffer_allocator_vtable_free,
            max_allocation_size: array_buffer_allocator_vtable_max_allocation_size,
            get_page_allocator: array_buffer_allocator_vtable_get_page_allocator,
        },
    },));

pub unsafe fn snapshot_creator_construct_for_cxx_with_v8_isolate(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    SnapshotCreator::construct_with_v8_isolate(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut isize),
        Ptr::new(i3 as *mut StartupData),
        i4 as u8 != 0,
    );
    0
}

pub unsafe fn snapshot_creator_construct_for_cxx_with_external_references(i0: usize, i1: usize, i2: usize) -> usize {
    SnapshotCreator::construct_with_external_references(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        Ptr::new(i1 as *mut isize),
        Ptr::new(i2 as *mut StartupData),
    );
    0
}

pub unsafe fn snapshot_creator_construct_for_cxx(i0: usize, i1: usize) -> usize {
    SnapshotCreator::construct(rt::this(Ptr::new(i0 as *mut SnapshotCreator)), Ptr::new(i1 as *mut CreateParams));
    0
}

pub unsafe fn snapshot_creator_construct_for_cxx_with_isolate(i0: usize, i1: usize, i2: usize) -> usize {
    SnapshotCreator::construct_with_isolate(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut CreateParams),
    );
    0
}

pub unsafe fn snapshot_creator_destroy_for_cxx(i0: usize) -> usize {
    SnapshotCreator::destroy(rt::this(Ptr::new(i0 as *mut SnapshotCreator)));
    0
}

pub unsafe fn snapshot_creator_get_isolate_for_cxx(i0: usize) -> usize {
    let r = SnapshotCreator::get_isolate(rt::this(Ptr::new(i0 as *mut SnapshotCreator)));
    r.raw() as usize
}

pub unsafe fn snapshot_creator_set_default_context_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
) -> usize {
    SnapshotCreator::set_default_context(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<SerializeInternalFieldsCallback, 2>([i2, i3]),
        rt::from_c_words::<SerializeContextDataCallback, 2>([i4, i5]),
        rt::from_c_words::<SerializeAPIWrapperCallback, 2>([s0, s1]),
    );
    0
}

pub unsafe fn snapshot_creator_add_context_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
) -> usize {
    let r = SnapshotCreator::add_context(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<SerializeInternalFieldsCallback, 2>([i2, i3]),
        rt::from_c_words::<SerializeContextDataCallback, 2>([i4, i5]),
        rt::from_c_words::<SerializeAPIWrapperCallback, 2>([s0, s1]),
    );
    r as usize
}

pub unsafe fn snapshot_creator_add_data_for_cxx(i0: usize, i1: usize) -> usize {
    let r = SnapshotCreator::add_data_usize(rt::this(Ptr::new(i0 as *mut SnapshotCreator)), i1 as usize);
    r as usize
}

pub unsafe fn snapshot_creator_add_data_for_cxx_context(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SnapshotCreator::add_data_context_usize(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as usize,
    );
    r as usize
}

pub unsafe fn snapshot_creator_create_blob_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = SnapshotCreator::create_blob(
        rt::this(Ptr::new(i0 as *mut SnapshotCreator)),
        FunctionCodeHandling::from_raw(i1 as i32),
    );
    rt::c_words::<StartupData, 2>(r)
}

pub unsafe fn startup_data_can_be_rehashed_for_cxx(i0: usize) -> usize {
    let r = StartupData::can_be_rehashed(rt::this(Ptr::new(i0 as *mut StartupData)));
    r as usize
}

pub unsafe fn startup_data_is_valid_for_cxx(i0: usize) -> usize {
    let r = StartupData::is_valid(rt::this(Ptr::new(i0 as *mut StartupData)));
    r as usize
}

pub unsafe fn v8_set_dcheck_error_handler_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_dcheck_error_handler(rt::fn_from_word::<
        Option<unsafe extern "C" fn(*const i8, i32, *const i8)>,
    >(i0));
    0
}

impl v8_initialization::V8 {
    /// Set the callback to invoke in case of Dcheck failures.
    pub unsafe fn set_dcheck_error_handler(that: Option<unsafe extern "C" fn(*const i8, i32, *const i8)>) {
        set_dcheck_function(that);
    }
}

pub unsafe fn v8_set_fatal_error_handler_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_fatal_error_handler(rt::fn_from_word::<
        Option<unsafe extern "C" fn(*const i8, i32, *const i8)>,
    >(i0));
    0
}

impl v8_initialization::V8 {
    /// Set the callback to invoke in the case of CHECK failures or fatal
    /// errors. This is distinct from Isolate::set_fatal_error_handler, which
    /// is invoked in response to API usage failures.
    pub unsafe fn set_fatal_error_handler(that: Option<unsafe extern "C" fn(*const i8, i32, *const i8)>) {
        set_fatal_function(that);
    }

    /// Enables the host application to provide a process-wide mechanism for
    /// allocating crash keys and setting/updating string values for them.
    /// Should be called before initializing any Isolate so that isolate and heap
    /// crash keys are recorded during Isolate initialization.
    ///
    /// Each call to `allocate` is expected to allocate a new crash key whose
    /// `CrashKey` handle remains valid for the lifetime of the process. V8 caches
    /// the returned handle when a crash key is updated multiple times. Both
    /// callbacks may be invoked concurrently from multiple Isolates/threads
    /// (V8 synchronizes concurrent `set` calls on the same `CrashKey`). Either
    /// both callbacks must be non-null, or both must be nullptr to unregister.
    pub unsafe fn set_crash_key_callbacks(
        allocate: Option<unsafe extern "C" fn(*const i8, i32) -> *mut rt::c_void>,
        set: Option<unsafe extern "C" fn(*mut rt::c_void, rt::Words<u64, u64>)>,
    ) {
        V8::set_crash_key_callbacks(allocate, set);
    }
}

pub unsafe fn v8_set_crash_key_callbacks_for_cxx(i0: usize, i1: usize) -> usize {
    v8_initialization::V8::set_crash_key_callbacks(
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, i32) -> *mut rt::c_void>>(i0),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, rt::Words<u64, u64>)>>(i1),
    );
    0
}

pub unsafe fn v8_set_flags_from_string_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_flags_from_string(Ptr::new(i0 as *mut i8));
    0
}

pub unsafe fn v8_set_flags_from_string_for_cxx_with_length(i0: usize, i1: usize) -> usize {
    v8_initialization::V8::set_flags_from_string_with_length(Ptr::new(i0 as *mut i8), i1 as usize);
    0
}

pub unsafe fn v8_set_flags_from_command_line_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_initialization::V8::set_flags_from_command_line(
        Ptr::new(i0 as *mut i32),
        Ptr::new(i1 as *mut Ptr<i8>),
        i2 as u8 != 0,
    );
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut ExtensionResource),
    pub delete: unsafe extern "C" fn(*mut ExtensionResource),
    pub is_cacheable: unsafe extern "C" fn(*const ExtensionResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut ExtensionResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const ExtensionResource) -> usize,
    pub estimate_shared_memory_usage: unsafe extern "C" fn(*const ExtensionResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut ExtensionResource),
    pub lock: unsafe extern "C" fn(*const ExtensionResource),
    pub unlock: unsafe extern "C" fn(*const ExtensionResource),
    pub data: unsafe extern "C" fn(*const ExtensionResource) -> *const i8,
    pub length: unsafe extern "C" fn(*const ExtensionResource) -> usize,
}

unsafe extern "C" fn extension_resource_vtable_destroy(p0: *mut ExtensionResource) { (*p0).destroy() }

unsafe extern "C" fn extension_resource_vtable_delete(p0: *mut ExtensionResource) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn extension_resource_vtable_is_cacheable(p0: *const ExtensionResource) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn extension_resource_vtable_unaccount(p0: *mut ExtensionResource, p1: *mut v8_isolate::Isolate) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn extension_resource_vtable_estimate_memory_usage(p0: *const ExtensionResource) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn extension_resource_vtable_estimate_shared_memory_usage(
    p0: *const ExtensionResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn extension_resource_vtable_dispose(p0: *mut ExtensionResource) { (*p0).dispose() }

unsafe extern "C" fn extension_resource_vtable_lock(p0: *const ExtensionResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn extension_resource_vtable_unlock(p0: *const ExtensionResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn extension_resource_vtable_data(p0: *const ExtensionResource) -> *const i8 { (*p0).data().raw() }

unsafe extern "C" fn extension_resource_vtable_length(p0: *const ExtensionResource) -> usize { (*p0).length() }

pub static EXTENSION_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExtensionResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExtensionResourceVtable {
            destroy: extension_resource_vtable_destroy,
            delete: extension_resource_vtable_delete,
            is_cacheable: extension_resource_vtable_is_cacheable,
            unaccount: extension_resource_vtable_unaccount,
            estimate_memory_usage: extension_resource_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: extension_resource_vtable_estimate_shared_memory_usage,
            dispose: extension_resource_vtable_dispose,
            lock: extension_resource_vtable_lock,
            unlock: extension_resource_vtable_unlock,
            data: extension_resource_vtable_data,
            length: extension_resource_vtable_length,
        },
    },));

pub unsafe fn register_extension_for_cxx(i0: usize) -> usize {
    register_extension(rt::from_c_words::<unique_ptr<Extension, default_delete<Extension>>, 1>([i0]));
    0
}

pub unsafe fn extension_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    Extension::construct(
        rt::this(Ptr::new(i0 as *mut Extension)),
        Ptr::new(i1 as *mut i8),
        Ptr::new(i2 as *mut i8),
        i3 as i32,
        Ptr::new(i4 as *mut Ptr<i8>),
        i5 as i32,
    );
    0
}

pub unsafe fn resource_constraints_configure_defaults_from_heap_size_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ResourceConstraints::configure_defaults_from_heap_size(
        rt::this(Ptr::new(i0 as *mut ResourceConstraints)),
        i1 as usize,
        i2 as usize,
    );
    0
}

pub unsafe fn resource_constraints_configure_defaults_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ResourceConstraints::configure_defaults(
        rt::this(Ptr::new(i0 as *mut ResourceConstraints)),
        i1 as usize,
        i2 as usize,
    );
    0
}

impl Internals {
    /// Returns v8::Isolate::Current(), but without needing to include the
    /// v8-isolate.h header.
    pub unsafe fn get_current_isolate() -> Ptr<v8_isolate::Isolate> { v8_isolate::Isolate::get_current() }
}

pub unsafe fn internals_get_current_isolate_for_cxx() -> usize {
    let r = Internals::get_current_isolate();
    r.raw() as usize
}

pub unsafe fn verify_handle_is_non_empty_for_cxx(i0: usize) -> usize {
    verify_handle_is_non_empty(i0 as u8 != 0);
    0
}

pub unsafe fn globalize_traced_reference_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = globalize_traced_reference(
        Ptr::new(i0 as *mut Isolate),
        i1 as usize,
        Ptr::new(i2 as *mut usize),
        TracedReferenceStoreMode::from_raw(i3 as i32),
        TracedReferenceHandling::from_raw(i4 as i32),
    );
    r.raw() as usize
}

pub unsafe fn move_traced_reference_for_cxx(i0: usize, i1: usize) -> usize {
    move_traced_reference(Ptr::new(i0 as *mut Ptr<usize>), Ptr::new(i1 as *mut Ptr<usize>));
    0
}

pub unsafe fn copy_traced_reference_for_cxx(i0: usize, i1: usize) -> usize {
    copy_traced_reference(Ptr::new(i0 as *mut Ptr<usize>), Ptr::new(i1 as *mut Ptr<usize>));
    0
}

pub unsafe fn dispose_traced_reference_for_cxx(i0: usize) -> usize {
    dispose_traced_reference(Ptr::new(i0 as *mut usize));
    0
}

pub unsafe fn globalize_reference_for_cxx(i0: usize, i1: usize) -> usize {
    let r = globalize_reference(Ptr::new(i0 as *mut Isolate), i1 as usize);
    r.raw() as usize
}

pub unsafe fn copy_global_reference_for_cxx(i0: usize) -> usize {
    let r = copy_global_reference(Ptr::new(i0 as *mut usize));
    r.raw() as usize
}

pub unsafe fn move_global_reference_for_cxx(i0: usize, i1: usize) -> usize {
    move_global_reference(Ptr::new(i0 as *mut Ptr<usize>), Ptr::new(i1 as *mut Ptr<usize>));
    0
}

pub unsafe fn make_weak_for_cxx_usize(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    make_weak_usize(
        Ptr::new(i0 as *mut usize),
        Ptr::new(i1 as *mut rt::c_void),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(i2),
        WeakCallbackType::from_raw(i3 as i32),
    );
    0
}

pub unsafe fn make_weak_usize(
    location: Ptr<usize>,
    parameter: Ptr<rt::c_void>,
    weak_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
    type_: WeakCallbackType,
) {
    GlobalHandles::make_weak_usize(location, parameter, weak_callback, type_);
}

pub unsafe fn make_weak_for_cxx(i0: usize) -> usize {
    make_weak(Ptr::new(i0 as *mut Ptr<usize>));
    0
}

pub unsafe fn clear_weak_for_cxx(i0: usize) -> usize {
    let r = clear_weak(Ptr::new(i0 as *mut usize));
    r.raw() as usize
}

pub unsafe fn annotate_strong_retainer_for_cxx(i0: usize, i1: usize) -> usize {
    annotate_strong_retainer(Ptr::new(i0 as *mut usize), Ptr::new(i1 as *mut i8));
    0
}

pub unsafe fn dispose_global_for_cxx(i0: usize) -> usize {
    dispose_global(Ptr::new(i0 as *mut usize));
    0
}

pub unsafe fn eternalize_for_cxx(i0: usize, i1: usize) -> usize {
    let r = eternalize(Ptr::new(i0 as *mut v8_isolate::Isolate), Ptr::new(i1 as *mut Value));
    r.raw() as usize
}

pub unsafe fn from_just_is_nothing_for_cxx() -> usize {
    from_just_is_nothing();
    0
}

/// Called when to_checked is called on an empty Maybe.
pub unsafe fn from_just_is_nothing() { Utils::api_check(false, c"v8::FromJust".p(), c"Maybe value is Nothing".p()); }

pub unsafe fn to_local_empty_for_cxx() -> usize {
    to_local_empty();
    0
}

/// Called when to_local_checked is called on an empty Local.
pub unsafe fn to_local_empty() { Utils::api_check(false, c"v8::ToLocalChecked".p(), c"Empty MaybeLocal".p()); }

pub unsafe fn internal_field_out_of_bounds_for_cxx(i0: usize) -> usize {
    internal_field_out_of_bounds(i0 as i32);
    0
}

pub unsafe fn handle_scope_operator_new_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::operator_new(i0 as usize);
    r.raw() as usize
}

pub unsafe fn handle_scope_operator_new_array_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::operator_new_array(i0 as usize);
    r.raw() as usize
}

pub unsafe fn handle_scope_operator_delete_for_cxx(i0: usize, i1: usize) -> usize {
    v8_local_handle::HandleScope::operator_delete(Ptr::new(i0 as *mut rt::c_void), i1 as usize);
    0
}

pub unsafe fn handle_scope_operator_delete_array_for_cxx(i0: usize, i1: usize) -> usize {
    v8_local_handle::HandleScope::operator_delete_array(Ptr::new(i0 as *mut rt::c_void), i1 as usize);
    0
}

pub unsafe fn handle_scope_number_of_handles_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::number_of_handles(Ptr::new(i0 as *mut v8_isolate::Isolate));
    r as usize
}

pub unsafe fn handle_scope_extend_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::extend(Ptr::new(i0 as *mut v8_isolate::Isolate));
    r.raw() as usize
}

pub unsafe fn handle_scope_delete_extensions_for_cxx(i0: usize, i1: usize) -> usize {
    v8_local_handle::HandleScope::delete_extensions(
        rt::this(Ptr::new(i0 as *mut v8_local_handle::HandleScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn escapable_handle_scope_base_construct_for_cxx(i0: usize, i1: usize) -> usize {
    EscapableHandleScopeBase::construct(
        rt::this(Ptr::new(i0 as *mut EscapableHandleScopeBase)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn escapable_handle_scope_base_escape_slot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = EscapableHandleScopeBase::escape_slot(
        rt::this(Ptr::new(i0 as *mut EscapableHandleScopeBase)),
        Ptr::new(i1 as *mut usize),
    );
    r.raw() as usize
}

pub unsafe fn seal_handle_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    SealHandleScope::construct(
        rt::this(Ptr::new(i0 as *mut SealHandleScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn seal_handle_scope_destroy_for_cxx(i0: usize) -> usize {
    SealHandleScope::destroy(rt::this(Ptr::new(i0 as *mut SealHandleScope)));
    0
}

pub unsafe fn data_is_module_for_cxx(i0: usize) -> usize {
    let r = Data::is_module(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_module_request_for_cxx(i0: usize) -> usize {
    let r = Data::is_module_request(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_fixed_array_for_cxx(i0: usize) -> usize {
    let r = Data::is_fixed_array(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_value_for_cxx(i0: usize) -> usize {
    let r = Data::is_value(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_private_for_cxx(i0: usize) -> usize {
    let r = Data::is_private(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_object_template_for_cxx(i0: usize) -> usize {
    let r = Data::is_object_template(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_function_template_for_cxx(i0: usize) -> usize {
    let r = Data::is_function_template(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_dictionary_template_for_cxx(i0: usize) -> usize {
    let r = Data::is_dictionary_template(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_context_for_cxx(i0: usize) -> usize {
    let r = Data::is_context(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn data_is_cpp_heap_external_for_cxx(i0: usize) -> usize {
    let r = Data::is_cpp_heap_external(rt::this(Ptr::new(i0 as *mut Data)));
    r as usize
}

pub unsafe fn context_enter_for_cxx(i0: usize) -> usize {
    Context::enter(rt::this(Ptr::new(i0 as *mut Context)));
    0
}

pub unsafe fn context_exit_for_cxx(i0: usize) -> usize {
    Context::exit(rt::this(Ptr::new(i0 as *mut Context)));
    0
}

pub unsafe fn backup_incumbent_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    BackupIncumbentScope::construct(
        rt::this(Ptr::new(i0 as *mut BackupIncumbentScope)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    0
}

pub unsafe fn backup_incumbent_scope_destroy_for_cxx(i0: usize) -> usize {
    BackupIncumbentScope::destroy(rt::this(Ptr::new(i0 as *mut BackupIncumbentScope)));
    0
}

pub unsafe fn context_get_number_of_embedder_data_fields_for_cxx(i0: usize) -> usize {
    let r = Context::get_number_of_embedder_data_fields(rt::this(Ptr::new(i0 as *mut Context)));
    r as usize
}

pub unsafe fn context_slow_get_embedder_data_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::slow_get_embedder_data(rt::this(Ptr::new(i0 as *mut Context)), i1 as i32);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn context_set_embedder_data_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Context::set_embedder_data(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn context_slow_get_embedder_data_v2_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::slow_get_embedder_data_v2(rt::this(Ptr::new(i0 as *mut Context)), i1 as i32);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn context_set_embedder_data_v2_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Context::set_embedder_data_v2(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    0
}

pub unsafe fn context_set_embedder_data_v3_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Context::set_embedder_data_v3(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    0
}

pub unsafe fn context_get_aligned_pointer_from_embedder_data_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r =
        Context::get_aligned_pointer_from_embedder_data(rt::this(Ptr::new(i0 as *mut Context)), i1 as i32, i2 as u16);
    r.raw() as usize
}

pub unsafe fn context_slow_get_aligned_pointer_from_embedder_data_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Context::slow_get_aligned_pointer_from_embedder_data(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        i2 as CppHeapPointerTag,
    );
    r.raw() as usize
}

pub unsafe fn context_set_aligned_pointer_in_embedder_data_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    Context::set_aligned_pointer_in_embedder_data_void(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        Ptr::new(i2 as *mut rt::c_void),
        i3 as u16,
    );
    0
}

pub unsafe fn context_set_aligned_pointer_in_embedder_data_v2_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    Context::set_aligned_pointer_in_embedder_data_v2_void(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        Ptr::new(i2 as *mut rt::c_void),
        i3 as u16,
    );
    0
}

pub unsafe fn context_set_aligned_pointer_in_embedder_data_internal_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    Context::set_aligned_pointer_in_embedder_data_internal(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        Ptr::new(i2 as *mut rt::c_void),
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn context_set_aligned_pointer_in_embedder_data_internal_v2_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    Context::set_aligned_pointer_in_embedder_data_internal_v2(
        rt::this(Ptr::new(i0 as *mut Context)),
        i1 as i32,
        Ptr::new(i2 as *mut rt::c_void),
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn template_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    Template::set(
        rt::this(Ptr::new(i0 as *mut Template)),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        i3 as PropertyAttribute,
    );
    0
}

pub unsafe fn template_set_private_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    Template::set_private(
        rt::this(Ptr::new(i0 as *mut Template)),
        rt::from_c_words::<Local<Private>, 1>([i1]),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        i3 as PropertyAttribute,
    );
    0
}

pub unsafe fn template_set_accessor_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    Template::set_accessor_property(
        rt::this(Ptr::new(i0 as *mut Template)),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i2]),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i3]),
        i4 as PropertyAttribute,
    );
    0
}

pub unsafe fn function_template_prototype_template_for_cxx(i0: usize) -> usize {
    let r = FunctionTemplate::prototype_template(rt::this(Ptr::new(i0 as *mut FunctionTemplate)));
    let w_r = rt::c_words::<Local<ObjectTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_set_prototype_provider_template_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_prototype_provider_template(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_new(
    i_isolate: Ptr<Isolate>,
    callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    data: Local<Data>,
    signature: Local<Signature>,
    length: i32,
    behavior: ConstructorBehavior,
    do_not_cache: bool,
    cached_property_name: Local<Private>,
    side_effect_type: SideEffectType,
    c_function_overloads: Ptr<span<CFunction>>,
) -> DirectHandle<FunctionTemplateInfo> {
    let obj = i_isolate.factory().new_function_template_info(length, do_not_cache);
    // Disallow GC until all fields of obj have acceptable types.
    let raw = obj.deref();
    if !signature.base.is_empty() {
        raw.set_signature(
            TaggedUnion::from_tagged(Utils::open_direct_handle_signature(signature.deref()).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if !cached_property_name.base.is_empty() {
        raw.set_cached_property_name(
            Utils::open_direct_handle_data(cached_property_name.deref().cast()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if matches!(behavior, ConstructorBehavior::Throw) {
        raw.set_remove_prototype(true);
    }
    if callback.is_some() {
        Utils::to_local_function_template_info(obj).set_call_handler(
            callback,
            data,
            side_effect_type,
            c_function_overloads,
        );
    }
    obj
}

pub unsafe fn function_template_inherit_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::inherit(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_make_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
) -> usize {
    let r = FunctionTemplate::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        rt::from_c_words::<Local<Signature>, 1>([i3]),
        i4 as i32,
        ConstructorBehavior::from_raw(i5 as i32),
        SideEffectType::from_raw(s0 as i32),
        Ptr::new(s1 as *mut CFunction),
        s2 as u16,
        s3 as u16,
        s4 as u16,
    );
    let w_r = rt::c_words::<Local<FunctionTemplate>, 1>(r);
    w_r[0]
}

impl FunctionTemplate {
    /// Creates a function template.
    pub unsafe fn make(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
        c_function: Ptr<CFunction>,
        instance_type: u16,
        allowed_receiver_instance_type_range_start: u16,
        allowed_receiver_instance_type_range_end: u16,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        // Changes to the environment cannot be captured in the snapshot. Expect no
        // function templates when the isolate is created for serialization.
        if !Utils::api_check(
            c_function.is_null() || matches!(behavior, ConstructorBehavior::Throw),
            c"FunctionTemplate::New".p(),
            c"Fast API calls are not supported for constructor functions".p(),
        ) {
            return Local::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            signature,
            length,
            behavior,
            false,
            Local::new(),
            side_effect_type,
            Ptr::to(&mut if !c_function.is_null() {
                span::with_first(c_function, 1)
            } else {
                span::<CFunction>::new()
            }),
        );
        if instance_type != 0 {
            if !Utils::api_check(
                is_in_range(
                    instance_type as i32,
                    Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
                    Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE,
                ),
                c"FunctionTemplate::New".p(),
                c"instance_type is outside the range of valid JSApiObject types".p(),
            ) {
                return Local::new();
            }
            templ.set_instance_type(instance_type as i32);
        }
        if allowed_receiver_instance_type_range_start != 0 || allowed_receiver_instance_type_range_end != 0 {
            if !Utils::api_check(
                Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE <= allowed_receiver_instance_type_range_start as i32
                    && allowed_receiver_instance_type_range_start <= allowed_receiver_instance_type_range_end
                    && allowed_receiver_instance_type_range_end as i32 <= Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE,
                c"FunctionTemplate::New".p(),
                c"allowed receiver instance type range is outside the range of valid JSApiObject types".p(),
            ) {
                return Local::new();
            }
            templ.set_allowed_receiver_instance_type_range(
                allowed_receiver_instance_type_range_start as i32,
                allowed_receiver_instance_type_range_end as i32,
            );
        }
        Utils::to_local_function_template_info(templ)
    }
}

pub unsafe fn function_template_new_with_c_function_overloads_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
) -> usize {
    let r = FunctionTemplate::new_with_c_function_overloads(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        rt::from_c_words::<Local<Signature>, 1>([i3]),
        i4 as i32,
        ConstructorBehavior::from_raw(i5 as i32),
        SideEffectType::from_raw(s0 as i32),
        Ptr::new(s1 as *mut span<CFunction>),
    );
    let w_r = rt::c_words::<Local<FunctionTemplate>, 1>(r);
    w_r[0]
}

impl FunctionTemplate {
    /// Creates a function template for multiple overloaded fast API calls.
    pub unsafe fn new_with_c_function_overloads(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
        c_function_overloads: Ptr<span<CFunction>>,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        // Check that all overloads of the fast API callback have different numbers of
        // parameters. Since the number of overloads is supposed to be small, just
        // comparing them with each other should be fine.
        for i in 0..c_function_overloads.size() {
            for j in i + 1..c_function_overloads.size() {
                check_ne!(
                    c_function_overloads.data().add(i).argument_count(),
                    c_function_overloads.data().add(j).argument_count(),
                    c"c_function_overloads.data()[i].ArgumentCount() != c_function_overloads.data()[j].ArgumentCount()"
                );
            }
        }
        if !Utils::api_check(
            c_function_overloads.empty() || matches!(behavior, ConstructorBehavior::Throw),
            c"FunctionTemplate::NewWithCFunctionOverloads".p(),
            c"Fast API calls are not supported for constructor functions".p(),
        ) {
            return Local::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            signature,
            length,
            behavior,
            false,
            Local::new(),
            side_effect_type,
            c_function_overloads,
        );
        Utils::to_local_function_template_info(templ)
    }
}

pub unsafe fn function_template_new_with_cache_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
) -> usize {
    let r = FunctionTemplate::new_with_cache(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Private>, 1>([i2]),
        rt::from_c_words::<Local<Data>, 1>([i3]),
        rt::from_c_words::<Local<Signature>, 1>([i4]),
        i5 as i32,
        SideEffectType::from_raw(s0 as i32),
    );
    let w_r = rt::c_words::<Local<FunctionTemplate>, 1>(r);
    w_r[0]
}

impl FunctionTemplate {
    /// Creates a function template backed/cached by a private property.
    pub unsafe fn new_with_cache(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        cache_property: Local<Private>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            signature,
            length,
            ConstructorBehavior::Allow,
            false,
            cache_property,
            side_effect_type,
            Ptr::to(&mut span::<CFunction>::new()),
        );
        Utils::to_local_function_template_info(templ)
    }
}

pub unsafe fn signature_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        Signature::make(Ptr::new(i0 as *mut v8_isolate::Isolate), rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]));
    let w_r = rt::c_words::<Local<Signature>, 1>(r);
    w_r[0]
}

impl FunctionTemplate {
    /// Set the call-handler callback for a FunctionTemplate.  This
    /// callback is called whenever the function created from this
    /// FunctionTemplate is called. The 'c_function' represents a fast
    /// API call, see the comment above the class declaration.
    pub unsafe fn set_call_handler(
        &self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        mut data: Local<Data>,
        side_effect_type: SideEffectType,
        c_function_overloads: Ptr<span<CFunction>>,
    ) {
        let info = Utils::open_direct_handle_function_template(self.p());
        ensure_not_published(info, c"v8::FunctionTemplate::SetCallHandler".p());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        info.set_has_side_effects(!matches!(side_effect_type, SideEffectType::HasNoSideEffect));
        info.set_callback(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(callback));
        if data.base.is_empty() {
            data = Local::<Data>::from_local_primitive(undefined(i_isolate.cast()));
        }
        // "Release" callback and callback data fields.
        info.set_callback_data(
            Utils::open_direct_handle_data(data.deref()).deref_object(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !c_function_overloads.empty() {
            let function_count = c_function_overloads.size() as u32;
            let function_overloads = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
                function_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..function_count {
                let c_function = c_function_overloads.data().offset(i as isize);
                let overload = <DirectHandle<Foreign>>::from_handle(
                    i_isolate
                        .factory()
                        .new_foreign::<{ C_FUNCTION_TAG }>(c_function.raw() as usize, AllocationType::Young),
                );
                function_overloads.set_value(
                    i,
                    TaggedObject::from_tagged_impl(overload.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            FunctionTemplateInfo::set_c_function_overloads(i_isolate, info, function_overloads);
        }
    }
}

pub unsafe fn function_template_set_call_handler_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    FunctionTemplate::set_call_handler(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        SideEffectType::from_raw(i3 as i32),
        Ptr::new(i4 as *mut span<CFunction>),
    );
    0
}

pub unsafe fn make_accessor_info(
    i_isolate: Ptr<Isolate>,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
    mut setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    replace_on_access: bool,
) -> DirectHandle<AccessorInfo> {
    let obj = i_isolate.factory().new_accessor_info();
    obj.set_getter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(getter));
    if setter.is_none() {
        setter = Some(Accessors::reconfigure_to_data_property_c);
    }
    obj.set_setter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(setter));
    let mut accessor_name = Utils::open_direct_handle_name(name.deref());
    if !is_unique_name_name(accessor_name.deref()) {
        accessor_name = <DirectHandle<Name>>::from_direct_handle(
            i_isolate.factory().internalize_string_direct_handle_string(cast::<String, Name, _, _>(accessor_name)),
        );
    }
    let raw_obj = obj.deref();
    if data.base.is_empty() {
        raw_obj.set_data(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    } else {
        raw_obj.set_data(
            Utils::open_direct_handle_data(data.deref()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    raw_obj.set_name(accessor_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_obj.set_replace_on_access(replace_on_access);
    raw_obj.set_initial_property_attributes(NONE);
    obj
}

pub unsafe fn function_template_instance_template_for_cxx(i0: usize) -> usize {
    let r = FunctionTemplate::instance_template(rt::this(Ptr::new(i0 as *mut FunctionTemplate)));
    let w_r = rt::c_words::<Local<ObjectTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_set_length_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_length(rt::this(Ptr::new(i0 as *mut FunctionTemplate)), i1 as i32);
    0
}

pub unsafe fn function_template_set_class_name_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_class_name(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_set_interface_name_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_interface_name(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_set_exception_context_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_exception_context(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        ExceptionContext::from_raw(i1 as u32),
    );
    0
}

pub unsafe fn function_template_set_accept_any_receiver_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_accept_any_receiver(rt::this(Ptr::new(i0 as *mut FunctionTemplate)), i1 as u8 != 0);
    0
}

pub unsafe fn function_template_read_only_prototype_for_cxx(i0: usize) -> usize {
    FunctionTemplate::read_only_prototype(rt::this(Ptr::new(i0 as *mut FunctionTemplate)));
    0
}

pub unsafe fn function_template_remove_prototype_for_cxx(i0: usize) -> usize {
    FunctionTemplate::remove_prototype(rt::this(Ptr::new(i0 as *mut FunctionTemplate)));
    0
}

pub unsafe fn object_template_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ObjectTemplate::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<ObjectTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn template_set_accessor(
    template_obj: Ptr<Template>,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
    setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    attribute: PropertyAttribute,
    replace_on_access: bool,
    getter_side_effect_type: SideEffectType,
    setter_side_effect_type: SideEffectType,
) {
    let info = Utils::open_direct_handle_template(template_obj);
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let accessor_info = make_accessor_info(i_isolate, name, getter, setter, data, replace_on_access);
    let raw = accessor_info.deref();
    raw.set_initial_property_attributes(attribute);
    raw.set_getter_side_effect_type(getter_side_effect_type);
    raw.set_setter_side_effect_type(setter_side_effect_type);
    ApiNatives::add_native_data_property(i_isolate, info, accessor_info);
}

impl Template {
    /// Sets a "data property" on the object template, see
    /// https://tc39.es/ecma262/#sec-object-type.
    ///
    /// Whenever the property with the given name is accessed on objects
    /// created from this Template the getter and setter callbacks
    /// are called instead of getting and setting the property directly
    /// on the JavaScript object.
    /// Note that in case a property is written via a "child" object, the setter
    /// will not be called according to the JavaScript specification. See
    /// https://tc39.es/ecma262/#sec-ordinary-object-internal-methods-and-internal-slots-set-p-v-receiver.
    ///
    /// \param name The name of the data property for which an accessor is added.
    /// \param getter The callback to invoke when getting the property.
    /// \param setter The callback to invoke when setting the property.
    /// \param data A piece of data that will be passed to the getter and setter
    ///  callbacks whenever they are invoked.
    /// \param attribute The attributes of the property for which an accessor
    ///  is added.
    pub unsafe fn set_native_data_property(
        &self,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
        setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>,
        data: Local<Data>,
        attribute: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) {
        template_set_accessor(
            self.p(),
            name,
            getter,
            setter,
            data,
            attribute,
            false,
            getter_side_effect_type,
            setter_side_effect_type,
        );
    }
}

pub unsafe fn template_set_native_data_property_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
) -> usize {
    Template::set_native_data_property(
        rt::this(Ptr::new(i0 as *mut Template)),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
        i5 as PropertyAttribute,
        SideEffectType::from_raw(s0 as i32),
        SideEffectType::from_raw(s1 as i32),
    );
    0
}

impl Template {
    /// Like set_native_data_property, but V8 will replace the native data property
    /// with a real data property on first access.
    pub unsafe fn set_lazy_data_property(
        &self,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        attribute: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) {
        template_set_accessor(
            self.p(),
            name,
            getter,
            None,
            data,
            attribute,
            true,
            getter_side_effect_type,
            setter_side_effect_type,
        );
    }
}

pub unsafe fn template_set_lazy_data_property_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
) -> usize {
    Template::set_lazy_data_property(
        rt::this(Ptr::new(i0 as *mut Template)),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>>(i2),
        rt::from_c_words::<Local<Data>, 1>([i3]),
        i4 as PropertyAttribute,
        SideEffectType::from_raw(i5 as i32),
        SideEffectType::from_raw(s0 as i32),
    );
    0
}

pub unsafe fn template_set_intrinsic_data_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    Template::set_intrinsic_data_property(
        rt::this(Ptr::new(i0 as *mut Template)),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        Intrinsic::from_raw(i2 as u32),
        i3 as PropertyAttribute,
    );
    0
}

pub unsafe fn create_interceptor_info_indexed(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u32, u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    deleter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe extern "C" fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    mut data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    // TODO(saelo): instead of an in-sandbox struct with a lot of external
    // pointers (with different tags), consider creating an object in trusted
    // space instead. That way, only a single reference going out of the sandbox
    // would be required.
    let obj = i_isolate.factory().new_interceptor_info(InterceptorKind::Indexed, AllocationType::Old);
    if getter.is_some() {
        obj.set_indexed_getter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(getter));
    }
    if setter.is_some() {
        obj.set_indexed_setter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(setter));
    }
    if query.is_some() {
        obj.set_indexed_query(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(query));
    }
    if descriptor.is_some() {
        obj.set_indexed_descriptor(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(descriptor));
    }
    if deleter.is_some() {
        obj.set_indexed_deleter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(deleter));
    }
    if enumerator.is_some() {
        obj.set_indexed_enumerator(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(enumerator));
    }
    if definer.is_some() {
        obj.set_indexed_definer(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(definer));
    }
    obj.set_can_intercept_symbols(bitand_4(flags, property_handler_flags::ONLY_INTERCEPT_STRINGS).not());
    obj.set_non_masking(bitand_4(flags, property_handler_flags::NON_MASKING).to_mask_type() != 0);
    obj.set_has_no_side_effect(bitand_4(flags, property_handler_flags::HAS_NO_SIDE_EFFECT).to_mask_type() != 0);
    obj.set_has_dont_delete_property(
        bitand_4(flags, property_handler_flags::HAS_DONT_DELETE_PROPERTY).to_mask_type() != 0,
    );
    if data.base.is_empty() {
        data = Local::<Data>::from_local_primitive(undefined(i_isolate.cast()));
    }
    obj.set_data(Utils::open_direct_handle_data(data.deref()).deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    obj
}

pub unsafe fn create_interceptor_info_named(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>,
    deleter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe extern "C" fn(u64, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    mut data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    // TODO(saelo): instead of an in-sandbox struct with a lot of external
    // pointers (with different tags), consider creating an object in trusted
    // space instead. That way, only a single reference going out of the sandbox
    // would be required.
    let obj = i_isolate.factory().new_interceptor_info(InterceptorKind::Named, AllocationType::Old);
    if getter.is_some() {
        obj.set_named_getter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(getter));
    }
    if setter.is_some() {
        obj.set_named_setter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(setter));
    }
    if query.is_some() {
        obj.set_named_query(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(query));
    }
    if descriptor.is_some() {
        obj.set_named_descriptor(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(descriptor));
    }
    if deleter.is_some() {
        obj.set_named_deleter(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(deleter));
    }
    if enumerator.is_some() {
        obj.set_named_enumerator(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(enumerator));
    }
    if definer.is_some() {
        obj.set_named_definer(IsolateForSandbox::from_isolate(i_isolate), rt::fn_address(definer));
    }
    obj.set_can_intercept_symbols(bitand_4(flags, property_handler_flags::ONLY_INTERCEPT_STRINGS).not());
    obj.set_non_masking(bitand_4(flags, property_handler_flags::NON_MASKING).to_mask_type() != 0);
    obj.set_has_no_side_effect(bitand_4(flags, property_handler_flags::HAS_NO_SIDE_EFFECT).to_mask_type() != 0);
    obj.set_has_dont_delete_property(
        bitand_4(flags, property_handler_flags::HAS_DONT_DELETE_PROPERTY).to_mask_type() != 0,
    );
    if data.base.is_empty() {
        data = Local::<Data>::from_local_primitive(undefined(i_isolate.cast()));
    }
    obj.set_data(Utils::open_direct_handle_data(data.deref()).deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    obj
}

pub unsafe fn create_named_interceptor_info(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe extern "C" fn(u64, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    let interceptor = create_interceptor_info_named(
        i_isolate, getter, setter, query, descriptor, remover, enumerator, definer, data, flags,
    );
    interceptor
}

pub unsafe fn create_indexed_interceptor_info(
    i_isolate: Ptr<Isolate>,
    getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u32, u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe extern "C" fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    let interceptor = create_interceptor_info_indexed(
        i_isolate, getter, setter, query, descriptor, remover, enumerator, definer, data, flags,
    );
    interceptor
}

pub unsafe fn object_template_set_named_property_handler(
    templ: Ptr<ObjectTemplate>,
    getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<unsafe extern "C" fn(u64, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    data: Local<Data>,
    flags: PropertyHandlerFlags,
) {
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let cons = ensure_constructor(i_isolate, templ);
    ensure_not_published(cons, c"ObjectTemplateSetNamedPropertyHandler".p());
    let obj = create_named_interceptor_info(
        i_isolate,
        getter,
        setter,
        query,
        descriptor,
        remover,
        enumerator,
        definer,
        data,
        Flags::from_flag(flags),
    );
    FunctionTemplateInfo::set_named_property_handler(
        i_isolate,
        cons,
        DirectHandleUndefinedUnionInterceptorInfo::from_direct_handle_interceptor_info(obj),
    );
}

pub unsafe fn object_template_set_handler_for_cxx(i0: usize, i1: usize) -> usize {
    ObjectTemplate::set_handler(
        rt::this(Ptr::new(i0 as *mut ObjectTemplate)),
        Ptr::new(i1 as *mut NamedPropertyHandlerConfiguration),
    );
    0
}

pub unsafe fn object_template_mark_as_undetectable_for_cxx(i0: usize) -> usize {
    ObjectTemplate::mark_as_undetectable(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    0
}

impl ObjectTemplate {
    /// Sets access check callback on the object template and enables access
    /// checks.
    ///
    /// When accessing properties on instances of this object template,
    /// the access check callback will be called to determine whether or
    /// not to allow cross-context access to the properties.
    pub unsafe fn set_access_check_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64) -> bool>,
        mut data: Local<Value>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetAccessCheckCallback".p());
        let info = i_isolate.factory().new_access_check_info();
        let foreign = from_c_data_api_access_check_callback_tag(i_isolate, callback);
        info.set_callback(
            TaggedUnionForeign::from_tagged_union_3(foreign.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if data.base.is_empty() {
            data = Local::<Value>::from_local_primitive(undefined(i_isolate.cast()));
        }
        info.set_data(
            Utils::open_direct_handle_data(data.deref().cast()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_access_check_info(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionAccessCheckInfo::from_direct_handle_access_check_info(info),
        );
        cons.set_needs_access_check(true);
    }
}

pub unsafe fn object_template_set_access_check_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ObjectTemplate::set_access_check_callback(
        rt::this(Ptr::new(i0 as *mut ObjectTemplate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64) -> bool>>(i1),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

impl ObjectTemplate {
    /// Like set_access_check_callback but invokes an interceptor on failed access
    /// checks instead of looking up all-can-read properties. You can only use
    /// either this method or set_access_check_callback, but not both at the same
    /// time.
    pub unsafe fn set_access_check_callback_and_handler(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64) -> bool>,
        named_handler: Ptr<NamedPropertyHandlerConfiguration>,
        indexed_handler: Ptr<IndexedPropertyHandlerConfiguration>,
        mut data: Local<Value>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetAccessCheckCallbackWithHandler".p());
        let info = i_isolate.factory().new_access_check_info();
        let foreign = from_c_data_api_access_check_callback_tag(i_isolate, callback);
        info.set_callback(
            TaggedUnionForeign::from_tagged_union_3(foreign.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let named_interceptor = create_named_interceptor_info(
            i_isolate,
            named_handler.getter,
            named_handler.setter,
            named_handler.query,
            named_handler.descriptor,
            named_handler.deleter,
            named_handler.enumerator,
            named_handler.definer,
            named_handler.data,
            Flags::from_flag(named_handler.flags),
        );
        info.set_named_interceptor(
            TaggedUnionInterceptorInfo::from_tagged(named_interceptor.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let indexed_interceptor = create_indexed_interceptor_info(
            i_isolate,
            indexed_handler.getter,
            indexed_handler.setter,
            indexed_handler.query,
            indexed_handler.descriptor,
            indexed_handler.deleter,
            indexed_handler.enumerator,
            indexed_handler.definer,
            indexed_handler.data,
            Flags::from_flag(indexed_handler.flags),
        );
        if indexed_handler.index_of.is_some() {
            indexed_interceptor.set_indexed_index_of(
                IsolateForSandbox::from_isolate(i_isolate),
                rt::fn_address(indexed_handler.index_of),
            );
        }
        if indexed_handler.iterable_to_list.is_some() {
            indexed_interceptor.set_indexed_iterable_to_list(
                IsolateForSandbox::from_isolate(i_isolate),
                rt::fn_address(indexed_handler.iterable_to_list),
            );
        }
        info.set_indexed_interceptor(
            TaggedUnionInterceptorInfo::from_tagged(indexed_interceptor.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if data.base.is_empty() {
            data = Local::<Value>::from_local_primitive(undefined(i_isolate.cast()));
        }
        info.set_data(
            Utils::open_direct_handle_data(data.deref().cast()).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_access_check_info(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionAccessCheckInfo::from_direct_handle_access_check_info(info),
        );
        cons.set_needs_access_check(true);
    }
}

pub unsafe fn object_template_set_access_check_callback_and_handler_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    ObjectTemplate::set_access_check_callback_and_handler(
        rt::this(Ptr::new(i0 as *mut ObjectTemplate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64) -> bool>>(i1),
        Ptr::new(i2 as *mut NamedPropertyHandlerConfiguration),
        Ptr::new(i3 as *mut IndexedPropertyHandlerConfiguration),
        rt::from_c_words::<Local<Value>, 1>([i4]),
    );
    0
}

pub unsafe fn object_template_set_handler_for_cxx_indexed_property_handler_configuration(
    i0: usize,
    i1: usize,
) -> usize {
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        rt::this(Ptr::new(i0 as *mut ObjectTemplate)),
        Ptr::new(i1 as *mut IndexedPropertyHandlerConfiguration),
    );
    0
}

impl ObjectTemplate {
    /// Sets the callback to be used when calling instances created from
    /// this template as a function.  If no callback is set, instances
    /// behave like normal JavaScript objects that cannot be called as a
    /// function.
    pub unsafe fn set_call_as_function_handler(
        &self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, self.p());
        ensure_not_published(cons, c"v8::ObjectTemplate::SetCallAsFunctionHandler".p());
        // This template is just a container for callback and data values and thus
        // it's not supposed to be instantiated. Don't cache it.
        let do_not_cache = true;
        let length: i32 = 0;
        let templ = i_isolate.factory().new_function_template_info(length, do_not_cache);
        templ.set_is_object_template_call_handler(true);
        Utils::to_local_function_template_info(templ).set_call_handler(
            callback,
            data,
            SideEffectType::HasSideEffect,
            Ptr::to(&mut span::<CFunction>::new()),
        );
        FunctionTemplateInfo::set_instance_call_handler(
            i_isolate,
            cons,
            DirectHandleUndefinedUnionFunctionTemplateInfo::from_direct_handle_function_template_info(templ),
        );
    }
}

pub unsafe fn object_template_set_call_as_function_handler_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ObjectTemplate::set_call_as_function_handler(
        rt::this(Ptr::new(i0 as *mut ObjectTemplate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    0
}

pub unsafe fn object_template_internal_field_count_for_cxx(i0: usize) -> usize {
    let r = ObjectTemplate::internal_field_count(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    r as usize
}

pub unsafe fn object_template_set_internal_field_count_for_cxx(i0: usize, i1: usize) -> usize {
    ObjectTemplate::set_internal_field_count(rt::this(Ptr::new(i0 as *mut ObjectTemplate)), i1 as i32);
    0
}

pub unsafe fn object_template_is_immutable_proto_for_cxx(i0: usize) -> usize {
    let r = ObjectTemplate::is_immutable_proto(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    r as usize
}

pub unsafe fn object_template_set_immutable_proto_for_cxx(i0: usize) -> usize {
    ObjectTemplate::set_immutable_proto(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    0
}

pub unsafe fn object_template_is_code_like_for_cxx(i0: usize) -> usize {
    let r = ObjectTemplate::is_code_like(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    r as usize
}

pub unsafe fn object_template_set_code_like_for_cxx(i0: usize) -> usize {
    ObjectTemplate::set_code_like(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    0
}

pub unsafe fn dictionary_template_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = DictionaryTemplate::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<span<string_view>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<Local<DictionaryTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn dictionary_template_new_instance_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = DictionaryTemplate::new_instance(
        rt::this(Ptr::new(i0 as *mut DictionaryTemplate)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<span<MaybeLocal<Value>>, 2>([i2, i3]),
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn cached_data_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    CachedData::construct(
        rt::this(Ptr::new(i0 as *mut CachedData)),
        Ptr::new(i1 as *mut u8),
        i2 as i32,
        BufferPolicy::from_raw(i3 as u32),
    );
    0
}

pub unsafe fn cached_data_destroy_for_cxx(i0: usize) -> usize {
    CachedData::destroy(rt::this(Ptr::new(i0 as *mut CachedData)));
    0
}

pub unsafe fn cached_data_compatibility_check_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CachedData::compatibility_check(
        rt::this(Ptr::new(i0 as *mut CachedData)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<CompatibilityCheckResult, 1>(r);
    w_r[0]
}

pub unsafe fn streamed_source_construct_for_cxx_external_source_stream(i0: usize, i1: usize, i2: usize) -> usize {
    StreamedSource::construct_external_source_stream(
        rt::this(Ptr::new(i0 as *mut StreamedSource)),
        rt::from_c_words::<unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>>, 1>([i1]),
        StreamedSourceEncoding::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn streamed_source_construct_for_cxx(i0: usize, i1: usize) -> usize {
    StreamedSource::construct(
        rt::this(Ptr::new(i0 as *mut StreamedSource)),
        rt::from_c_words::<unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>, 1>(
            [i1],
        ),
    );
    0
}

pub unsafe fn streamed_source_destroy_for_cxx(i0: usize) -> usize {
    StreamedSource::destroy(rt::this(Ptr::new(i0 as *mut StreamedSource)));
    0
}

pub unsafe fn unbound_script_bind_to_current_context_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::bind_to_current_context(rt::this(Ptr::new(i0 as *mut UnboundScript)));
    let w_r = rt::c_words::<Local<v8_script::Script>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_script_get_id_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_id(rt::this(Ptr::new(i0 as *mut UnboundScript)));
    r as usize
}

pub unsafe fn unbound_script_script_id_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::script_id(rt::this(Ptr::new(i0 as *mut UnboundScript)));
    r as usize
}

pub unsafe fn unbound_script_get_line_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = UnboundScript::get_line_number(rt::this(Ptr::new(i0 as *mut UnboundScript)), i1 as i32);
    r as usize
}

pub unsafe fn unbound_script_get_column_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = UnboundScript::get_column_number(rt::this(Ptr::new(i0 as *mut UnboundScript)), i1 as i32);
    r as usize
}

pub unsafe fn unbound_script_get_script_name_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_script_name(rt::this(Ptr::new(i0 as *mut UnboundScript)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_script_get_source_url_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_source_url(rt::this(Ptr::new(i0 as *mut UnboundScript)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_script_get_source_mapping_url_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_source_mapping_url(rt::this(Ptr::new(i0 as *mut UnboundScript)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_module_script_get_source_url_for_cxx(i0: usize) -> usize {
    let r = UnboundModuleScript::get_source_url(rt::this(Ptr::new(i0 as *mut UnboundModuleScript)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_module_script_script_id_for_cxx(i0: usize) -> usize {
    let r = UnboundModuleScript::script_id(rt::this(Ptr::new(i0 as *mut UnboundModuleScript)));
    r as usize
}

pub unsafe fn unbound_module_script_get_source_mapping_url_for_cxx(i0: usize) -> usize {
    let r = UnboundModuleScript::get_source_mapping_url(rt::this(Ptr::new(i0 as *mut UnboundModuleScript)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_run_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Script::run(
        rt::this(Ptr::new(i0 as *mut v8_script::Script)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_run_for_cxx_with_host_defined_options(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_script::Script::run_with_host_defined_options(
        rt::this(Ptr::new(i0 as *mut v8_script::Script)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_or_module_get_resource_name_for_cxx(i0: usize) -> usize {
    let r = ScriptOrModule::get_resource_name(rt::this(Ptr::new(i0 as *mut ScriptOrModule)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_or_module_host_defined_options_for_cxx(i0: usize) -> usize {
    let r = ScriptOrModule::host_defined_options(rt::this(Ptr::new(i0 as *mut ScriptOrModule)));
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn script_get_unbound_script_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::get_unbound_script(rt::this(Ptr::new(i0 as *mut v8_script::Script)));
    let w_r = rt::c_words::<Local<UnboundScript>, 1>(r);
    w_r[0]
}

pub unsafe fn script_script_id_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::script_id(rt::this(Ptr::new(i0 as *mut v8_script::Script)));
    r as usize
}

pub unsafe fn script_get_resource_name_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::get_resource_name(rt::this(Ptr::new(i0 as *mut v8_script::Script)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_get_produced_compile_hints_for_cxx(i0: usize, i1: usize) -> usize {
    v8_script::Script::get_produced_compile_hints(
        rt::this(Ptr::new(i1 as *mut v8_script::Script)),
        Ptr::new(i0 as *mut vector<i32, allocator<i32>>),
    );
    i0
}

pub unsafe fn script_get_compile_hints_collector_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::get_compile_hints_collector(rt::this(Ptr::new(i0 as *mut v8_script::Script)));
    let w_r = rt::c_words::<Local<CompileHintsCollector>, 1>(r);
    w_r[0]
}

pub unsafe fn compile_hints_collector_get_compile_hints_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    CompileHintsCollector::get_compile_hints(
        rt::this(Ptr::new(i1 as *mut CompileHintsCollector)),
        Ptr::new(i0 as *mut vector<i32, allocator<i32>>),
        Ptr::new(i2 as *mut v8_isolate::Isolate),
    );
    i0
}

pub unsafe fn primitive_array_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = PrimitiveArray::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as i32);
    let w_r = rt::c_words::<Local<PrimitiveArray>, 1>(r);
    w_r[0]
}

pub unsafe fn primitive_array_length_for_cxx(i0: usize) -> usize {
    let r = PrimitiveArray::length(rt::this(Ptr::new(i0 as *mut PrimitiveArray)));
    r as usize
}

pub unsafe fn primitive_array_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    PrimitiveArray::set(
        rt::this(Ptr::new(i0 as *mut PrimitiveArray)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as i32,
        rt::from_c_words::<Local<Primitive>, 1>([i3]),
    );
    0
}

pub unsafe fn primitive_array_get_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = PrimitiveArray::get(
        rt::this(Ptr::new(i0 as *mut PrimitiveArray)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as i32,
    );
    let w_r = rt::c_words::<Local<Primitive>, 1>(r);
    w_r[0]
}

pub unsafe fn primitive_array_check_cast_for_cxx(i0: usize) -> usize {
    PrimitiveArray::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn fixed_array_length_for_cxx(i0: usize) -> usize {
    let r = v8_data::FixedArray::length(rt::this(Ptr::new(i0 as *mut v8_data::FixedArray)));
    r as usize
}

pub unsafe fn fixed_array_get_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_data::FixedArray::get(rt::this(Ptr::new(i0 as *mut v8_data::FixedArray)), i1 as i32);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn module_request_get_specifier_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_specifier(rt::this(Ptr::new(i0 as *mut ModuleRequest)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn module_request_get_phase_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_phase(rt::this(Ptr::new(i0 as *mut ModuleRequest)));
    let w_r = rt::c_words::<ModuleImportPhase, 1>(r);
    w_r[0]
}

pub unsafe fn module_request_get_source_offset_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_source_offset(rt::this(Ptr::new(i0 as *mut ModuleRequest)));
    r as usize
}

pub unsafe fn module_request_get_import_attributes_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_import_attributes(rt::this(Ptr::new(i0 as *mut ModuleRequest)));
    let w_r = rt::c_words::<Local<v8_data::FixedArray>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_resource_name_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_resource_name(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_status_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_status(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    let w_r = rt::c_words::<ModuleStatus, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_exception_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_exception(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_module_requests_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_module_requests(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    let w_r = rt::c_words::<Local<v8_data::FixedArray>, 1>(r);
    w_r[0]
}

pub unsafe fn module_source_offset_to_location_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::source_offset_to_location(rt::this(Ptr::new(i0 as *mut v8_script::Module)), i1 as i32);
    let w_r = rt::c_words::<Location, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_module_namespace_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::get_module_namespace(
        rt::this(Ptr::new(i0 as *mut v8_script::Module)),
        ModuleImportPhase::from_raw(i1 as i32),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_unbound_module_script_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_unbound_module_script(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    let w_r = rt::c_words::<Local<UnboundModuleScript>, 1>(r);
    w_r[0]
}

pub unsafe fn module_script_id_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::script_id(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    r as usize
}

pub unsafe fn module_has_top_level_await_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::has_top_level_await(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    r as usize
}

pub unsafe fn module_is_graph_async_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::is_graph_async(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    r as usize
}

pub unsafe fn module_is_source_text_module_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::is_source_text_module(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    r as usize
}

pub unsafe fn module_is_synthetic_module_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::is_synthetic_module(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    r as usize
}

pub unsafe fn module_get_identity_hash_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_identity_hash(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    r as usize
}

impl v8_script::Module {
    /// Similar to the variant that takes resolve_module_callback and
    /// ResolveSourceCallback, but uses the index into the array that is returned
    /// by get_module_requests() instead of the specifier and import attributes to
    /// identify the requests.
    pub unsafe fn instantiate_module(
        &self,
        context: Local<Context>,
        module_callback: Option<unsafe extern "C" fn(u64, usize, u64) -> u64>,
        source_callback: Option<unsafe extern "C" fn(u64, usize, u64) -> u64>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_InstantiateModule
            )
        );
        let callbacks = UserResolveCallbacks::new();
        callbacks.module_callback_by_index().write_unaligned(module_callback);
        callbacks.source_callback_by_index().write_unaligned(source_callback);
        if !Module::instantiate(i_isolate, Utils::open_handle_module(self.p()), context, callbacks.p()) {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }
}

pub unsafe fn module_instantiate_module_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_script::Module::instantiate_module(
        rt::this(Ptr::new(i0 as *mut v8_script::Module)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, usize, u64) -> u64>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, usize, u64) -> u64>>(i3),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

impl v8_script::Module {
    /// Instantiates the module and its dependencies.
    ///
    /// Returns an empty Maybe<bool> if an exception occurred during
    /// instantiation. (In the case where the callback throws an exception, that
    /// exception is propagated.)
    pub unsafe fn instantiate_module_2(
        &self,
        context: Local<Context>,
        module_callback: Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>,
        source_callback: Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_InstantiateModule
            )
        );
        let callbacks = UserResolveCallbacks::new();
        callbacks.module_callback().write_unaligned(module_callback);
        callbacks.source_callback().write_unaligned(source_callback);
        if !Module::instantiate(i_isolate, Utils::open_handle_module(self.p()), context, callbacks.p()) {
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }
}

pub unsafe fn module_instantiate_module_for_cxx_2(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_script::Module::instantiate_module_2(
        rt::this(Ptr::new(i0 as *mut v8_script::Module)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>>(i3),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn module_evaluate_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::evaluate(
        rt::this(Ptr::new(i0 as *mut v8_script::Module)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn module_evaluate_for_import_defer_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::evaluate_for_import_defer(
        rt::this(Ptr::new(i0 as *mut v8_script::Module)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn module_create_synthetic_module_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_script::Module::create_synthetic_module(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        Ptr::new(i2 as *mut span<Local<v8_primitive::String>>),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64) -> u64>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
    );
    let w_r = rt::c_words::<Local<v8_script::Module>, 1>(r);
    w_r[0]
}

impl v8_script::Module {
    /// Creates a new SyntheticModule with the specified export names, where
    /// evaluation_steps will be executed upon module evaluation.
    /// export_names must not contain duplicates.
    /// module_name is used solely for logging/debugging and doesn't affect module
    /// behavior.
    pub unsafe fn create_synthetic_module(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        module_name: Local<v8_primitive::String>,
        export_names: Ptr<span<Local<v8_primitive::String>>>,
        evaluation_steps: Option<unsafe extern "C" fn(u64, u64) -> u64>,
        host_defined_options: Local<Data>,
    ) -> Local<Self> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let i_module_name = Utils::open_direct_handle_string(module_name.deref());
        let i_export_names = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
            export_names.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let i_export_names_len = *Ptr::to(&mut i_export_names.ulength()).value_move();
        for i in 0..i_export_names_len {
            let str_ = i_isolate.factory().internalize_string_direct_handle_string(Utils::open_direct_handle_string(
                (*export_names.index(i as usize)).deref(),
            ));
            i_export_names.set_value(i, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        }
        let i_host_defined_options: DirectHandle<Object, Handle<Object>> = if host_defined_options.base.is_empty() {
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(i_isolate.factory().undefined_value())
        } else {
            Utils::open_direct_handle_data(host_defined_options.deref())
        };
        Utils::to_local_module(<DirectHandle<Module>>::from_handle_synthetic_module(
            i_isolate.factory().new_synthetic_module(
                i_module_name,
                i_export_names,
                evaluation_steps,
                i_host_defined_options,
            ),
        ))
    }
}

pub unsafe fn module_create_synthetic_module_for_cxx_2(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_script::Module::create_synthetic_module_2(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        Ptr::new(i2 as *mut span<Local<v8_primitive::String>>),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64) -> u64>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
    );
    let w_r = rt::c_words::<Local<v8_script::Module>, 1>(r);
    w_r[0]
}

impl v8_script::Module {
    /// TODO(https://crbug.com/545375591): Advance to V8_DEPRECATED and then remove
    /// this overload once all embedders have been migrated to the one above.
    pub unsafe fn create_synthetic_module_2(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        module_name: Local<v8_primitive::String>,
        export_names: Ptr<span<Local<v8_primitive::String>>>,
        evaluation_steps: Option<unsafe extern "C" fn(u64, u64) -> u64>,
        host_defined_options: Local<Data>,
    ) -> Local<Self> {
        // TODO(https://crbug.com/545375591): Remove once
        // LegacySyntheticModuleEvaluationSteps is gone.

        // Cast from 'v8::MaybeLocal<v8::Value> (*)(v8::Local<v8::Context>,
        // v8::Local<v8::Module>)' to 'v8::MaybeLocal<v8::Promise>
        // (*)(v8::Local<v8::Context>, v8::Local<v8::Module>)'. Both return types are
        // pointer-sized, trivially copyable handle wrappers, so they share the same
        // representation. SyntheticModule::evaluate() checks at runtime that the
        // returned value really is a Promise.
        let promise_returning_steps = evaluation_steps;
        Self::create_synthetic_module(
            v8_isolate,
            module_name,
            export_names,
            promise_returning_steps,
            host_defined_options,
        )
    }
}

pub unsafe fn module_get_synthetic_module_host_defined_options_for_cxx(i0: usize) -> usize {
    let r =
        v8_script::Module::get_synthetic_module_host_defined_options(rt::this(Ptr::new(i0 as *mut v8_script::Module)));
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn module_set_synthetic_module_export_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_script::Module::set_synthetic_module_export(
        rt::this(Ptr::new(i0 as *mut v8_script::Module)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_stalled_top_level_await_messages_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_script::Module::get_stalled_top_level_await_messages(
        rt::this(Ptr::new(i1 as *mut v8_script::Module)),
        Ptr::new(i0 as *mut pair<LocalVector<v8_script::Module>, LocalVector<Message>>),
        Ptr::new(i2 as *mut v8_isolate::Isolate),
    );
    i0
}

pub unsafe fn script_compiler_compile_unbound_internal_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_unbound_internal(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ScriptCompilerSource),
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<UnboundScript>, 1>(r);
    w_r[0]
}

impl ScriptCompiler {
    pub unsafe fn compile_unbound_internal(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source: Ptr<ScriptCompilerSource>,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<UnboundScript> {
        let i_isolate = v8_isolate.cast::<Isolate>();
        rt::object!(
            api_scope = EnterV8NoScriptScope::<InternalEscapableScope>::construct(
                i_isolate,
                v8_isolate.get_current_context(),
                RuntimeCallCounterId::API_ScriptCompiler_CompileUnbound
            )
        );
        let str_ = Utils::open_handle_ptr(source.source_string.deref());
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2712.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.compile".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC2712.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileScript".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"V8.CompileScript".p(), h);
        }
        let script_details = get_script_details(
            i_isolate,
            source.resource_name,
            source.resource_line_offset,
            source.resource_column_offset,
            source.source_map_url,
            source.host_defined_options,
            source.resource_options,
        );
        let maybe_function_info: MaybeDirectHandle<SharedFunctionInfo>;
        if (options & Self::CONSUME_CODE_CACHE) as i32 != 0 {
            if source.consume_cache_task.to_bool() {
                // Take ownership of the internal deserialization task and clear it off
                // the consume task on the source.
                rt::scoped!(unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>, deserialize_task = unique_ptr::new_move(source.consume_cache_task.impl_.p()));
                maybe_function_info = Compiler::get_shared_function_info_for_script_with_deserialize_task(
                    i_isolate,
                    str_,
                    script_details.p(),
                    deserialize_task.get(),
                    options,
                    no_cache_reason,
                    NativesFlag::NOT_NATIVES_CODE,
                    source.compilation_details.p(),
                );
                source.cached_data.m().rejected = deserialize_task.rejected();
            } else {
                // AlignedCachedData takes care of pointer-aligning the data.
                rt::scoped!(unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>>, cached_data = make_unique_aligned_cached_data(source.cached_data.data, source.cached_data.length));
                maybe_function_info = Compiler::get_shared_function_info_for_script_with_cached_data(
                    i_isolate,
                    str_,
                    script_details.p(),
                    cached_data.get(),
                    options,
                    no_cache_reason,
                    NativesFlag::NOT_NATIVES_CODE,
                    source.compilation_details.p(),
                );
                source.cached_data.m().rejected = cached_data.rejected();
            }
        } else if (options & Self::CONSUME_COMPILE_HINTS) as i32 != 0 {
            maybe_function_info = Compiler::get_shared_function_info_for_script_with_compile_hints(
                i_isolate,
                str_,
                script_details.p(),
                source.compile_hint_callback,
                source.compile_hint_callback_data,
                options,
                no_cache_reason,
                NativesFlag::NOT_NATIVES_CODE,
                source.compilation_details.p(),
            );
        } else {
            // Compile without any cache.
            maybe_function_info = Compiler::get_shared_function_info_for_script(
                i_isolate,
                str_,
                script_details.p(),
                options,
                no_cache_reason,
                NativesFlag::NOT_NATIVES_CODE,
                source.compilation_details.p(),
            );
        }
        if !maybe_function_info.to_handle(result.p()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<UnboundScript>(to_api_handle::<UnboundScript>(
            DirectHandle::from_direct_handle_shared_function_info(result),
        )))
    }
}

pub unsafe fn script_compiler_compile_unbound_script_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_unbound_script(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ScriptCompilerSource),
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<UnboundScript>, 1>(r);
    w_r[0]
}

pub unsafe fn script_compiler_compile_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        Ptr::new(i1 as *mut ScriptCompilerSource),
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Script>, 1>(r);
    w_r[0]
}

pub unsafe fn script_compiler_compile_module_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_module(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ScriptCompilerSource),
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Module>, 1>(r);
    w_r[0]
}

pub unsafe fn script_compiler_compile_function_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
) -> usize {
    let r = ScriptCompiler::compile_function(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        Ptr::new(i1 as *mut ScriptCompilerSource),
        i2 as usize,
        Ptr::new(i3 as *mut Local<v8_primitive::String>),
        i4 as usize,
        Ptr::new(i5 as *mut Local<v8_object::Object>),
        s0 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(s1 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<Function>, 1>(r);
    w_r[0]
}

pub unsafe fn script_streaming_task_run_for_cxx(i0: usize) -> usize {
    ScriptStreamingTask::run(rt::this(Ptr::new(i0 as *mut ScriptStreamingTask)));
    0
}

pub unsafe fn script_compiler_start_streaming_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
) -> usize {
    let r = ScriptCompiler::start_streaming(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut StreamedSource),
        v8_script::ScriptType::from_raw(i2 as i32),
        i3 as ScriptCompilerCompileOptions,
        rt::fn_from_word::<Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>>(i4),
        Ptr::new(i5 as *mut rt::c_void),
    );
    r.raw() as usize
}

impl ScriptCompiler {
    /// Returns a task which streams script data into V8, or NULL if the script
    /// cannot be streamed. The user is responsible for running the task on a
    /// background thread and deleting it. When ran, the task starts parsing the
    /// script, and it will request data from the StreamedSource as needed. When
    /// ScriptStreamingTask::Run exits, all data has been streamed and the script
    /// can be compiled (see Compile below).
    ///
    /// This API allows to start the streaming with as little data as possible, and
    /// the remaining data (for example, the ScriptOrigin) is passed to Compile.
    pub unsafe fn start_streaming(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        source: Ptr<StreamedSource>,
        type_: v8_script::ScriptType,
        options: ScriptCompilerCompileOptions,
        compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: Ptr<rt::c_void>,
    ) -> Ptr<ScriptStreamingTask> {
        Utils::api_check(
            Self::compile_options_is_valid(options),
            c"v8::ScriptCompiler::StartStreaming".p(),
            c"Invalid CompileOptions".p(),
        );
        if !V8_FLAGS.script_streaming.to_value() {
            return Ptr::null();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let data = source.impl_();
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = make_unique_background_compile_task(data, i_isolate, type_, options, source.compilation_details(), compile_hint_callback, compile_hint_callback_data));
        data.task.assign_move::<(), (), ()>(task.p());
        rt::new_at(
            rt::operator_new(size_of::<ScriptStreamingTask>()).cast::<ScriptStreamingTask>(),
            ScriptStreamingTask::new(data),
        )
    }
}

pub unsafe fn consume_code_cache_task_construct_for_cxx(i0: usize, i1: usize) -> usize {
    ConsumeCodeCacheTask::construct(
        rt::this(Ptr::new(i0 as *mut ConsumeCodeCacheTask)),
        rt::from_c_words::<unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>, 1>([i1]),
    );
    0
}

pub unsafe fn consume_code_cache_task_destroy_for_cxx(i0: usize) -> usize {
    ConsumeCodeCacheTask::destroy(rt::this(Ptr::new(i0 as *mut ConsumeCodeCacheTask)));
    0
}

pub unsafe fn consume_code_cache_task_run_for_cxx(i0: usize) -> usize {
    ConsumeCodeCacheTask::run(rt::this(Ptr::new(i0 as *mut ConsumeCodeCacheTask)));
    0
}

pub unsafe fn consume_code_cache_task_source_text_available_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    ConsumeCodeCacheTask::source_text_available(
        rt::this(Ptr::new(i0 as *mut ConsumeCodeCacheTask)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        Ptr::new(i3 as *mut ScriptOrigin),
    );
    0
}

pub unsafe fn consume_code_cache_task_should_merge_with_existing_script_for_cxx(i0: usize) -> usize {
    let r =
        ConsumeCodeCacheTask::should_merge_with_existing_script(rt::this(Ptr::new(i0 as *mut ConsumeCodeCacheTask)));
    r as usize
}

pub unsafe fn consume_code_cache_task_merge_with_existing_script_for_cxx(i0: usize) -> usize {
    ConsumeCodeCacheTask::merge_with_existing_script(rt::this(Ptr::new(i0 as *mut ConsumeCodeCacheTask)));
    0
}

pub unsafe fn script_compiler_start_consuming_code_cache_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ScriptCompiler::start_consuming_code_cache(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<unique_ptr<CachedData, default_delete<CachedData>>, 1>([i1]),
    );
    r.raw() as usize
}

pub unsafe fn script_compiler_start_consuming_code_cache_on_background_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ScriptCompiler::start_consuming_code_cache_on_background(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<unique_ptr<CachedData, default_delete<CachedData>>, 1>([i1]),
    );
    r.raw() as usize
}

impl ScriptCompiler {
    /// Compiles a streamed script (bound to current context).
    ///
    /// This can only be called after the streaming has finished
    /// (ScriptStreamingTask has been run). V8 doesn't construct the source string
    /// during streaming, so the embedder needs to pass the full source here.
    pub unsafe fn compile_streamed_source(
        context: Local<Context>,
        v8_source: Ptr<StreamedSource>,
        full_source_string: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<v8_script::Script> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ScriptCompiler_Compile)
        );
        let i_isolate = api_scope.i_isolate();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2981.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.compile".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC2981.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedScript".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedScript".p(),
                h,
            );
        }
        let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
        if !compile_streamed_source(i_isolate, v8_source, full_source_string, origin).to_handle(sfi.p()) {
            i_isolate.report_pending_messages(true);
            return MaybeLocal::new();
        }
        let generic = to_api_handle::<UnboundScript>(DirectHandle::from_direct_handle_shared_function_info(sfi));
        if generic.base.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<v8_script::Script>(generic.bind_to_current_context()))
    }
}

pub unsafe fn script_compiler_compile_for_cxx_streamed_source(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_streamed_source(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        Ptr::new(i1 as *mut StreamedSource),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        Ptr::new(i3 as *mut ScriptOrigin),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Script>, 1>(r);
    w_r[0]
}

impl ScriptCompiler {
    /// Compiles a streamed module script.
    ///
    /// This can only be called after the streaming has finished
    /// (ScriptStreamingTask has been run). V8 doesn't construct the source string
    /// during streaming, so the embedder needs to pass the full source here.
    pub unsafe fn compile_module_context(
        context: Local<Context>,
        v8_source: Ptr<StreamedSource>,
        full_source_string: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<v8_script::Module> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ScriptCompiler_Compile)
        );
        let i_isolate = api_scope.i_isolate();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC3001.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.compile".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC3001.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedModule".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedModule".p(),
                h,
            );
        }
        let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
        if !compile_streamed_source(i_isolate, v8_source, full_source_string, origin).to_handle(sfi.p()) {
            i_isolate.report_pending_messages(true);
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(api_scope.escape::<v8_script::Module>(to_api_handle::<v8_script::Module>(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_source_text_module(
                i_isolate.factory().new_source_text_module(sfi),
            ),
        )))
    }
}

pub unsafe fn script_compiler_compile_module_for_cxx_context(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_module_context(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        Ptr::new(i1 as *mut StreamedSource),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        Ptr::new(i3 as *mut ScriptOrigin),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Module>, 1>(r);
    w_r[0]
}

pub unsafe fn script_compiler_cached_data_version_tag_for_cxx() -> usize {
    let r = ScriptCompiler::cached_data_version_tag();
    r as usize
}

pub unsafe fn script_compiler_create_code_cache_for_cxx(i0: usize) -> usize {
    let r = ScriptCompiler::create_code_cache(rt::from_c_words::<Local<UnboundScript>, 1>([i0]));
    r.raw() as usize
}

pub unsafe fn script_compiler_create_code_cache_for_cxx_unbound_module_script(i0: usize) -> usize {
    let r =
        ScriptCompiler::create_code_cache_unbound_module_script(rt::from_c_words::<Local<UnboundModuleScript>, 1>([
            i0,
        ]));
    r.raw() as usize
}

pub unsafe fn script_compiler_create_code_cache_for_function_for_cxx(i0: usize) -> usize {
    let r = ScriptCompiler::create_code_cache_for_function(rt::from_c_words::<Local<Function>, 1>([i0]));
    r.raw() as usize
}

impl v8_script::Script {
    /// A shorthand for ScriptCompiler::compile().
    pub unsafe fn compile(
        context: Local<Context>,
        source: Local<v8_primitive::String>,
        origin: Ptr<ScriptOrigin>,
    ) -> MaybeLocal<Self> {
        if !origin.is_null() {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
            );
            return ScriptCompiler::compile(
                context,
                script_source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            );
        }
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(source, Ptr::null(), Ptr::null()));
        ScriptCompiler::compile(
            context,
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
    }
}

pub unsafe fn script_compile_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_script::Script::compile(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        Ptr::new(i2 as *mut ScriptOrigin),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Script>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_construct_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::construct(rt::this(Ptr::new(i0 as *mut TryCatch)), Ptr::new(i1 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn try_catch_destroy_for_cxx(i0: usize) -> usize {
    TryCatch::destroy(rt::this(Ptr::new(i0 as *mut TryCatch)));
    0
}

pub unsafe fn try_catch_operator_new_for_cxx(i0: usize) -> usize {
    let r = TryCatch::operator_new(i0 as usize);
    r.raw() as usize
}

pub unsafe fn try_catch_operator_new_array_for_cxx(i0: usize) -> usize {
    let r = TryCatch::operator_new_array(i0 as usize);
    r.raw() as usize
}

pub unsafe fn try_catch_operator_delete_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::operator_delete(Ptr::new(i0 as *mut rt::c_void), i1 as usize);
    0
}

pub unsafe fn try_catch_operator_delete_array_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::operator_delete_array(Ptr::new(i0 as *mut rt::c_void), i1 as usize);
    0
}

pub unsafe fn try_catch_has_caught_for_cxx(i0: usize) -> usize {
    let r = TryCatch::has_caught(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_has_terminated_for_cxx(i0: usize) -> usize {
    let r = TryCatch::has_terminated(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_re_throw_for_cxx(i0: usize) -> usize {
    let r = TryCatch::re_throw(rt::this(Ptr::new(i0 as *mut TryCatch)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_exception_for_cxx(i0: usize) -> usize {
    let r = TryCatch::exception(rt::this(Ptr::new(i0 as *mut TryCatch)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_stack_trace_for_cxx_with_exception(i0: usize, i1: usize) -> usize {
    let r = TryCatch::stack_trace_with_exception(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_stack_trace_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TryCatch::stack_trace(rt::this(Ptr::new(i0 as *mut TryCatch)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_message_for_cxx(i0: usize) -> usize {
    let r = TryCatch::message(rt::this(Ptr::new(i0 as *mut TryCatch)));
    let w_r = rt::c_words::<Local<Message>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_reset_for_cxx(i0: usize) -> usize {
    TryCatch::reset(rt::this(Ptr::new(i0 as *mut TryCatch)));
    0
}

pub unsafe fn try_catch_reset_internal_for_cxx(i0: usize) -> usize {
    TryCatch::reset_internal(rt::this(Ptr::new(i0 as *mut TryCatch)));
    0
}

pub unsafe fn try_catch_can_continue_for_cxx(i0: usize) -> usize {
    let r = TryCatch::can_continue(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_set_verbose_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_verbose(rt::this(Ptr::new(i0 as *mut TryCatch)), i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_is_verbose_for_cxx(i0: usize) -> usize {
    let r = TryCatch::is_verbose(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_set_capture_message_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_capture_message(rt::this(Ptr::new(i0 as *mut TryCatch)), i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_capture_message_for_cxx(i0: usize) -> usize {
    let r = TryCatch::capture_message(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_set_can_continue_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_can_continue(rt::this(Ptr::new(i0 as *mut TryCatch)), i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_rethrow_for_cxx(i0: usize) -> usize {
    let r = TryCatch::rethrow(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_set_rethrow_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_rethrow(rt::this(Ptr::new(i0 as *mut TryCatch)), i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_is_internal_for_cxx(i0: usize) -> usize {
    let r = TryCatch::is_internal(rt::this(Ptr::new(i0 as *mut TryCatch)));
    r as usize
}

pub unsafe fn try_catch_set_is_internal_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_is_internal(rt::this(Ptr::new(i0 as *mut TryCatch)), i1 as u8 != 0);
    0
}

pub unsafe fn message_get_for_cxx(i0: usize) -> usize {
    let r = Message::get(rt::this(Ptr::new(i0 as *mut Message)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_script_origin_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<ScriptOrigin, 40>(
        i0 as *mut ScriptOrigin,
        Message::get_script_origin(rt::this(Ptr::new(i1 as *mut Message))),
    );
    i0
}

pub unsafe fn script_origin_verify_host_defined_options_for_cxx(i0: usize) -> usize {
    ScriptOrigin::verify_host_defined_options(rt::this(Ptr::new(i0 as *mut ScriptOrigin)));
    0
}

pub unsafe fn message_get_script_resource_name_for_cxx(i0: usize) -> usize {
    let r = Message::get_script_resource_name(rt::this(Ptr::new(i0 as *mut Message)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_stack_trace_for_cxx(i0: usize) -> usize {
    let r = Message::get_stack_trace(rt::this(Ptr::new(i0 as *mut Message)));
    let w_r = rt::c_words::<Local<StackTrace>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_line_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        Message::get_line_number(rt::this(Ptr::new(i0 as *mut Message)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_start_position_for_cxx(i0: usize) -> usize {
    let r = Message::get_start_position(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_get_end_position_for_cxx(i0: usize) -> usize {
    let r = Message::get_end_position(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_error_level_for_cxx(i0: usize) -> usize {
    let r = Message::error_level(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_get_start_column_for_cxx(i0: usize) -> usize {
    let r = Message::get_start_column(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_get_wasm_function_index_for_cxx(i0: usize) -> usize {
    let r = Message::get_wasm_function_index(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_get_start_column_for_cxx_with_context(i0: usize, i1: usize) -> usize {
    let r = Message::get_start_column_with_context(
        rt::this(Ptr::new(i0 as *mut Message)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_end_column_for_cxx(i0: usize) -> usize {
    let r = Message::get_end_column(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_get_end_column_for_cxx_with_context(i0: usize, i1: usize) -> usize {
    let r = Message::get_end_column_with_context(
        rt::this(Ptr::new(i0 as *mut Message)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn message_is_shared_cross_origin_for_cxx(i0: usize) -> usize {
    let r = Message::is_shared_cross_origin(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_is_opaque_for_cxx(i0: usize) -> usize {
    let r = Message::is_opaque(rt::this(Ptr::new(i0 as *mut Message)));
    r as usize
}

pub unsafe fn message_get_source_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Message::get_source(rt::this(Ptr::new(i0 as *mut Message)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_source_line_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        Message::get_source_line(rt::this(Ptr::new(i0 as *mut Message)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn message_print_current_stack_trace_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Message::print_current_stack_trace(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ostream),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>>(i2),
    );
    0
}

impl Message {
    /// If provided, the callback can be used to selectively include
    /// or redact frames based on their script names. (true to include a frame)
    pub unsafe fn print_current_stack_trace(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        out: Ptr<ostream>,
        should_include_frame_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>,
    ) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        i_isolate.print_current_stack_trace(out, should_include_frame_callback);
    }
}

pub unsafe fn stack_trace_get_id_for_cxx(i0: usize) -> usize {
    let r = StackTrace::get_id(rt::this(Ptr::new(i0 as *mut StackTrace)));
    r as usize
}

pub unsafe fn stack_trace_get_frame_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = StackTrace::get_frame(
        rt::this(Ptr::new(i0 as *mut StackTrace)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as u32,
    );
    let w_r = rt::c_words::<Local<StackFrame>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_get_frame_count_for_cxx(i0: usize) -> usize {
    let r = StackTrace::get_frame_count(rt::this(Ptr::new(i0 as *mut StackTrace)));
    r as usize
}

pub unsafe fn stack_trace_current_stack_trace_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r =
        StackTrace::current_stack_trace(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as i32, i2 as StackTraceOptions);
    let w_r = rt::c_words::<Local<StackTrace>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_current_script_name_or_source_url_for_cxx(i0: usize) -> usize {
    let r = StackTrace::current_script_name_or_source_url(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_current_script_id_for_cxx(i0: usize) -> usize {
    let r = StackTrace::current_script_id(Ptr::new(i0 as *mut v8_isolate::Isolate));
    r as usize
}

pub unsafe fn stack_trace_current_script_ids_and_contexts_for_cxx(i0: usize, i1: usize, i2: usize) -> [usize; 2] {
    let r = StackTrace::current_script_ids_and_contexts(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<span<ScriptIdAndContext>, 2>([i1, i2]),
    );
    rt::c_words::<span<ScriptIdAndContext>, 2>(r)
}

pub unsafe fn stack_trace_current_script_data_for_cxx(i0: usize, i1: usize, i2: usize) -> [usize; 2] {
    let r = StackTrace::current_script_data(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<span<StackTraceScriptData>, 2>([i1, i2]),
    );
    rt::c_words::<span<StackTraceScriptData>, 2>(r)
}

pub unsafe fn stack_frame_get_location_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_location(rt::this(Ptr::new(i0 as *mut StackFrame)));
    let w_r = rt::c_words::<Location, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_source_position_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_source_position(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn stack_frame_get_script_id_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_id(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn stack_frame_get_script_name_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_name(rt::this(Ptr::new(i0 as *mut StackFrame)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_script_name_or_source_url_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_name_or_source_url(rt::this(Ptr::new(i0 as *mut StackFrame)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_script_source_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_source(rt::this(Ptr::new(i0 as *mut StackFrame)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_script_source_mapping_url_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_source_mapping_url(rt::this(Ptr::new(i0 as *mut StackFrame)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_function_name_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_function_name(rt::this(Ptr::new(i0 as *mut StackFrame)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_is_eval_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_eval(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn stack_frame_is_constructor_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_constructor(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn stack_frame_is_wasm_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_wasm(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn stack_frame_is_user_java_script_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_user_java_script(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn stack_frame_is_script_opaque_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_script_opaque(rt::this(Ptr::new(i0 as *mut StackFrame)));
    r as usize
}

pub unsafe fn json_parse_for_cxx(
    i0: usize,
    i1: usize,
    _2: usize,
    _3: usize,
    _4: usize,
    _5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
    s5: usize,
) -> usize {
    let r = JSON::parse(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        rt::from_c_words::<OptionalScriptOrigin, 6>([s0, s1, s2, s3, s4, s5]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn json_stringify_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = JSON::stringify(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_value_conveyor_construct_move_for_cxx(i0: usize, i1: usize) -> usize {
    SharedValueConveyor::construct_move(
        rt::this(Ptr::new(i0 as *mut SharedValueConveyor)),
        Ptr::new(i1 as *mut SharedValueConveyor),
    );
    0
}

pub unsafe fn shared_value_conveyor_destroy_for_cxx(i0: usize) -> usize {
    SharedValueConveyor::destroy(rt::this(Ptr::new(i0 as *mut SharedValueConveyor)));
    0
}

pub unsafe fn shared_value_conveyor_assign_move_for_cxx(i0: usize, i1: usize) -> usize {
    let r = SharedValueConveyor::assign_move(
        rt::this(Ptr::new(i0 as *mut SharedValueConveyor)),
        Ptr::new(i1 as *mut SharedValueConveyor),
    );
    r.raw() as usize
}

pub unsafe fn shared_value_conveyor_construct_for_cxx(i0: usize, i1: usize) -> usize {
    SharedValueConveyor::construct(
        rt::this(Ptr::new(i0 as *mut SharedValueConveyor)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn delegate_write_host_object_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::write_host_object(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_has_custom_host_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ValueSerializerDelegate::has_custom_host_object(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    r as usize
}

pub unsafe fn delegate_is_host_object_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::is_host_object(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_shared_array_buffer_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::get_shared_array_buffer_id(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<SharedArrayBuffer>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_wasm_module_transfer_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::get_wasm_module_transfer_id(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_wasm::WasmModuleObject>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_adopt_shared_value_conveyor_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::adopt_shared_value_conveyor(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut SharedValueConveyor),
    );
    r as usize
}

pub unsafe fn delegate_reallocate_buffer_memory_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ValueSerializerDelegate::reallocate_buffer_memory(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut rt::c_void),
        i2 as usize,
        Ptr::new(i3 as *mut usize),
    );
    r.raw() as usize
}

pub unsafe fn delegate_free_buffer_memory_for_cxx(i0: usize, i1: usize) -> usize {
    ValueSerializerDelegate::free_buffer_memory(
        rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)),
        Ptr::new(i1 as *mut rt::c_void),
    );
    0
}

pub unsafe fn value_serializer_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueSerializer::construct(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        SharedImmutableArrayBufferMode::from_raw(i2 as i32),
    );
    0
}

pub unsafe fn value_serializer_construct_for_cxx_with_delegate(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_value_serializer::ValueSerializer::construct_with_delegate(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut ValueSerializerDelegate),
        SharedImmutableArrayBufferMode::from_raw(i3 as i32),
    );
    0
}

pub unsafe fn value_serializer_destroy_for_cxx(i0: usize) -> usize {
    v8_value_serializer::ValueSerializer::destroy(rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)));
    0
}

pub unsafe fn value_serializer_write_header_for_cxx(i0: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_header(rt::this(Ptr::new(
        i0 as *mut v8_value_serializer::ValueSerializer,
    )));
    0
}

pub unsafe fn value_serializer_set_treat_array_buffer_views_as_host_objects_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::set_treat_array_buffer_views_as_host_objects(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        i1 as u8 != 0,
    );
    0
}

pub unsafe fn value_serializer_release_shared_immutable_backing_stores_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::release_shared_immutable_backing_stores(
        rt::this(Ptr::new(i1 as *mut v8_value_serializer::ValueSerializer)),
        Ptr::new(i0 as *mut VectorBackingStore),
    );
    i0
}

pub unsafe fn value_serializer_write_value_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_value_serializer::ValueSerializer::write_value(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_serializer_release_for_cxx(i0: usize) -> [usize; 2] {
    let r = v8_value_serializer::ValueSerializer::release(rt::this(Ptr::new(
        i0 as *mut v8_value_serializer::ValueSerializer,
    )));
    rt::c_words::<pair<Ptr<u8>, usize>, 2>(r)
}

pub unsafe fn value_serializer_transfer_array_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueSerializer::transfer_array_buffer(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        i1 as u32,
        rt::from_c_words::<Local<ArrayBuffer>, 1>([i2]),
    );
    0
}

pub unsafe fn value_serializer_write_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_uint32(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        i1 as u32,
    );
    0
}

pub unsafe fn value_serializer_write_uint64_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_uint64(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        i1 as usize,
    );
    0
}

pub unsafe fn value_serializer_write_double_for_cxx(i0: usize, f0: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_double(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        f64::from_bits(f0 as u64),
    );
    0
}

pub unsafe fn value_serializer_write_raw_bytes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_raw_bytes(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueSerializer)),
        Ptr::new(i1 as *mut rt::c_void),
        i2 as usize,
    );
    0
}

pub unsafe fn delegate_read_host_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ValueDeserializerDelegate::read_host_object(
        rt::this(Ptr::new(i0 as *mut ValueDeserializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_wasm_module_from_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueDeserializerDelegate::get_wasm_module_from_id(
        rt::this(Ptr::new(i0 as *mut ValueDeserializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_shared_array_buffer_from_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueDeserializerDelegate::get_shared_array_buffer_from_id(
        rt::this(Ptr::new(i0 as *mut ValueDeserializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_shared_value_conveyor_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ValueDeserializerDelegate::get_shared_value_conveyor(
        rt::this(Ptr::new(i0 as *mut ValueDeserializerDelegate)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    r.raw() as usize
}

pub unsafe fn value_deserializer_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_value_serializer::ValueDeserializer::construct(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut u8),
        i3 as usize,
    );
    0
}

pub unsafe fn value_deserializer_construct_for_cxx_with_delegate(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    v8_value_serializer::ValueDeserializer::construct_with_delegate(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut u8),
        i3 as usize,
        Ptr::new(i4 as *mut ValueDeserializerDelegate),
    );
    0
}

pub unsafe fn value_deserializer_destroy_for_cxx(i0: usize) -> usize {
    v8_value_serializer::ValueDeserializer::destroy(rt::this(Ptr::new(
        i0 as *mut v8_value_serializer::ValueDeserializer,
    )));
    0
}

pub unsafe fn value_deserializer_read_header_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_header(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_deserializer_set_supports_legacy_wire_format_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueDeserializer::set_supports_legacy_wire_format(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        i1 as u8 != 0,
    );
    0
}

pub unsafe fn value_deserializer_get_wire_format_version_for_cxx(i0: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::get_wire_format_version(rt::this(Ptr::new(
        i0 as *mut v8_value_serializer::ValueDeserializer,
    )));
    r as usize
}

pub unsafe fn value_deserializer_read_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_value(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn value_deserializer_transfer_array_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueDeserializer::transfer_array_buffer(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        i1 as u32,
        rt::from_c_words::<Local<ArrayBuffer>, 1>([i2]),
    );
    0
}

pub unsafe fn value_deserializer_transfer_shared_array_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueDeserializer::transfer_shared_array_buffer(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        i1 as u32,
        rt::from_c_words::<Local<SharedArrayBuffer>, 1>([i2]),
    );
    0
}

pub unsafe fn value_deserializer_set_shared_immutable_backing_stores_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueDeserializer::set_shared_immutable_backing_stores(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        Ptr::new(i1 as *mut VectorBackingStore),
    );
    0
}

pub unsafe fn value_deserializer_read_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_uint32(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        Ptr::new(i1 as *mut u32),
    );
    r as usize
}

pub unsafe fn value_deserializer_read_uint64_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_uint64(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        Ptr::new(i1 as *mut usize),
    );
    r as usize
}

pub unsafe fn value_deserializer_read_double_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_double(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        Ptr::new(i1 as *mut f64),
    );
    r as usize
}

pub unsafe fn value_deserializer_read_raw_bytes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_raw_bytes(
        rt::this(Ptr::new(i0 as *mut v8_value_serializer::ValueDeserializer)),
        i1 as usize,
        Ptr::new(i2 as *mut Ptr<rt::c_void>),
    );
    r as usize
}

pub unsafe fn value_full_is_undefined_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_undefined(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_full_is_null_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_null(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_full_is_true_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_true(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_full_is_false_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_false(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_primitive_for_cxx(i0: usize) -> usize {
    let r = Value::is_primitive(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_function_for_cxx(i0: usize) -> usize {
    let r = Value::is_function(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_name_for_cxx(i0: usize) -> usize {
    let r = Value::is_name(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_full_is_string_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_string(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_symbol_for_cxx(i0: usize) -> usize {
    let r = Value::is_symbol(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_array_buffer_base_for_cxx(i0: usize) -> usize {
    let r = Value::is_array_buffer_base(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_array_buffer_for_cxx(i0: usize) -> usize {
    let r = Value::is_array_buffer(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_array_buffer_view_for_cxx(i0: usize) -> usize {
    let r = Value::is_array_buffer_view(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_typed_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_typed_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_bigint64_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_bigint64_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_big_uint64_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_big_uint64_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_float16_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_float16_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_float32_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_float32_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_float64_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_float64_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_int16_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_int16_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_int32_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_int32_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_int8_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_int8_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_uint16_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint16_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_uint32_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint32_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_uint8_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint8_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_uint8_clamped_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint8_clamped_array(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_data_view_for_cxx(i0: usize) -> usize {
    let r = Value::is_data_view(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_shared_array_buffer_for_cxx(i0: usize) -> usize {
    let r = Value::is_shared_array_buffer(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_number_for_cxx(i0: usize) -> usize {
    let r = Value::is_number(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_bigint_for_cxx(i0: usize) -> usize {
    let r = Value::is_bigint(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_proxy_for_cxx(i0: usize) -> usize {
    let r = Value::is_proxy(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_arguments_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_arguments_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_bigint_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_bigint_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_boolean_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_boolean_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_number_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_number_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_string_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_string_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_symbol_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_symbol_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_date_for_cxx(i0: usize) -> usize {
    let r = Value::is_date(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_map_for_cxx(i0: usize) -> usize {
    let r = Value::is_map(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_set_for_cxx(i0: usize) -> usize {
    let r = Value::is_set(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_wasm_memory_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_wasm_memory_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_wasm_module_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_wasm_module_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_wasm_null_for_cxx(i0: usize) -> usize {
    let r = Value::is_wasm_null(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_weak_map_for_cxx(i0: usize) -> usize {
    let r = Value::is_weak_map(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_weak_set_for_cxx(i0: usize) -> usize {
    let r = Value::is_weak_set(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_weak_ref_for_cxx(i0: usize) -> usize {
    let r = Value::is_weak_ref(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_boolean_for_cxx(i0: usize) -> usize {
    let r = Value::is_boolean(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_external_for_cxx(i0: usize) -> usize {
    let r = Value::is_external(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_int32_for_cxx(i0: usize) -> usize {
    let r = Value::is_int32(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_uint32_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint32(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_native_error_for_cxx(i0: usize) -> usize {
    let r = Value::is_native_error(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_regexp_for_cxx(i0: usize) -> usize {
    let r = Value::is_regexp(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_async_function_for_cxx(i0: usize) -> usize {
    let r = Value::is_async_function(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_generator_function_for_cxx(i0: usize) -> usize {
    let r = Value::is_generator_function(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_generator_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_generator_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_map_iterator_for_cxx(i0: usize) -> usize {
    let r = Value::is_map_iterator(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_set_iterator_for_cxx(i0: usize) -> usize {
    let r = Value::is_set_iterator(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_promise_for_cxx(i0: usize) -> usize {
    let r = Value::is_promise(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_module_namespace_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_module_namespace_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_is_deferred_module_namespace_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_deferred_module_namespace_object(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn value_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_string(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_detail_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_detail_string(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_object(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_bigint_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_bigint(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn value_boolean_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::boolean_value(rt::this(Ptr::new(i0 as *mut Value)), Ptr::new(i1 as *mut v8_isolate::Isolate));
    r as usize
}

pub unsafe fn value_to_primitive_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_primitive(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Primitive>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_numeric_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_numeric(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Numeric>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_boolean_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_boolean(rt::this(Ptr::new(i0 as *mut Value)), Ptr::new(i1 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<Boolean>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_number(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_integer_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_integer(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Integer>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_int32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_int32(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Int32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_uint32(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Uint32>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_from_never_read_only_space_object_for_cxx(i0: usize) -> usize {
    let r = isolate_from_never_read_only_space_object(i0 as usize);
    r.raw() as usize
}

pub unsafe fn should_throw_on_error_for_cxx(i0: usize) -> usize {
    let r = should_throw_on_error(Ptr::new(i0 as *mut Isolate));
    r as usize
}

/// Returns if we need to throw when an error occurs. This infers the language
/// mode based on the current context and the closure. This returns true if the
/// language mode is strict.
pub unsafe fn should_throw_on_error(i_isolate: Ptr<Isolate>) -> bool {
    matches!(get_should_throw(i_isolate, nothing::<ShouldThrow>()), ShouldThrow::ThrowOnError)
}

pub unsafe fn internals_check_initialized_impl_for_cxx(i0: usize) -> usize {
    Internals::check_initialized_impl(Ptr::new(i0 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn value_check_cast_for_cxx(i0: usize) -> usize {
    Value::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn external_check_cast_for_cxx(i0: usize) -> usize {
    External::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn object_check_cast_for_cxx(i0: usize) -> usize {
    v8_object::Object::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn function_check_cast_for_cxx(i0: usize) -> usize {
    Function::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn boolean_check_cast_for_cxx(i0: usize) -> usize {
    Boolean::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn name_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::Name::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn string_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::String::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn symbol_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::Symbol::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn private_check_cast_for_cxx(i0: usize) -> usize {
    Private::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn fixed_array_check_cast_for_cxx(i0: usize) -> usize {
    v8_data::FixedArray::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn module_request_check_cast_for_cxx(i0: usize) -> usize {
    ModuleRequest::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn module_check_cast_for_cxx(i0: usize) -> usize {
    v8_script::Module::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn numeric_check_cast_for_cxx(i0: usize) -> usize {
    Numeric::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn number_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::Number::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn integer_check_cast_for_cxx(i0: usize) -> usize {
    Integer::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn int32_check_cast_for_cxx(i0: usize) -> usize {
    Int32::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn uint32_check_cast_for_cxx(i0: usize) -> usize {
    Uint32::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn bigint_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::BigInt::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn context_check_cast_for_cxx(i0: usize) -> usize {
    Context::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn array_check_cast_for_cxx(i0: usize) -> usize {
    Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn map_check_cast_for_cxx(i0: usize) -> usize {
    Map::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn set_check_cast_for_cxx(i0: usize) -> usize {
    Set::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn promise_check_cast_for_cxx(i0: usize) -> usize {
    Promise::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn resolver_check_cast_for_cxx(i0: usize) -> usize {
    PromiseResolver::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn proxy_check_cast_for_cxx(i0: usize) -> usize {
    Proxy::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn wasm_memory_object_check_cast_for_cxx(i0: usize) -> usize {
    v8_wasm::WasmMemoryObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn wasm_module_object_check_cast_for_cxx(i0: usize) -> usize {
    v8_wasm::WasmModuleObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn cpp_heap_external_check_cast_for_cxx(i0: usize) -> usize {
    CppHeapExternal::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn backing_store_destroy_for_cxx(i0: usize) -> usize {
    BackingStore::destroy(rt::this(Ptr::new(i0 as *mut BackingStore)));
    0
}

pub unsafe fn backing_store_data_for_cxx(i0: usize) -> usize {
    let r = BackingStore::data(rt::this(Ptr::new(i0 as *mut BackingStore)));
    r.raw() as usize
}

pub unsafe fn backing_store_byte_length_for_cxx(i0: usize) -> usize {
    let r = BackingStore::byte_length(rt::this(Ptr::new(i0 as *mut BackingStore)));
    r as usize
}

pub unsafe fn backing_store_byte_span_for_cxx(i0: usize) -> [usize; 2] {
    let r = BackingStore::byte_span(rt::this(Ptr::new(i0 as *mut BackingStore)));
    rt::c_words::<span<u8>, 2>(r)
}

pub unsafe fn backing_store_max_byte_length_for_cxx(i0: usize) -> usize {
    let r = BackingStore::max_byte_length(rt::this(Ptr::new(i0 as *mut BackingStore)));
    r as usize
}

pub unsafe fn backing_store_is_shared_for_cxx(i0: usize) -> usize {
    let r = BackingStore::is_shared(rt::this(Ptr::new(i0 as *mut BackingStore)));
    r as usize
}

pub unsafe fn backing_store_is_immutable_for_cxx(i0: usize) -> usize {
    let r = BackingStore::is_immutable(rt::this(Ptr::new(i0 as *mut BackingStore)));
    r as usize
}

pub unsafe fn backing_store_is_resizable_by_user_java_script_for_cxx(i0: usize) -> usize {
    let r = BackingStore::is_resizable_by_user_java_script(rt::this(Ptr::new(i0 as *mut BackingStore)));
    r as usize
}

pub unsafe fn backing_store_empty_deleter_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    BackingStore::empty_deleter(Ptr::new(i0 as *mut rt::c_void), i1 as usize, Ptr::new(i2 as *mut rt::c_void));
    0
}

pub unsafe fn array_buffer_base_get_backing_store_for_cxx(i0: usize) -> [usize; 2] {
    let r = ArrayBufferBase::get_backing_store(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    rt::c_words::<shared_ptr<BackingStore>, 2>(r)
}

pub unsafe fn array_buffer_base_data_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::data(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r.raw() as usize
}

pub unsafe fn array_buffer_base_is_resizable_by_user_java_script_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_resizable_by_user_java_script(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_base_check_cast_for_cxx(i0: usize) -> usize {
    ArrayBufferBase::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn array_buffer_check_cast_for_cxx(i0: usize) -> usize {
    ArrayBuffer::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn array_buffer_view_check_cast_for_cxx(i0: usize) -> usize {
    ArrayBufferView::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn typed_array_check_cast_for_cxx(i0: usize) -> usize {
    TypedArray::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn bigint64_array_check_cast_for_cxx(i0: usize) -> usize {
    BigInt64Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn big_uint64_array_check_cast_for_cxx(i0: usize) -> usize {
    BigUint64Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn float16_array_check_cast_for_cxx(i0: usize) -> usize {
    Float16Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn float32_array_check_cast_for_cxx(i0: usize) -> usize {
    Float32Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn float64_array_check_cast_for_cxx(i0: usize) -> usize {
    Float64Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn int16_array_check_cast_for_cxx(i0: usize) -> usize {
    Int16Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn int32_array_check_cast_for_cxx(i0: usize) -> usize {
    Int32Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn int8_array_check_cast_for_cxx(i0: usize) -> usize {
    Int8Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn uint16_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint16Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn uint32_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint32Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn uint8_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint8Array::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn uint8_clamped_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint8ClampedArray::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn data_view_check_cast_for_cxx(i0: usize) -> usize {
    DataView::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn shared_array_buffer_check_cast_for_cxx(i0: usize) -> usize {
    SharedArrayBuffer::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn date_check_cast_for_cxx(i0: usize) -> usize {
    Date::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn string_object_check_cast_for_cxx(i0: usize) -> usize {
    StringObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn symbol_object_check_cast_for_cxx(i0: usize) -> usize {
    SymbolObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn number_object_check_cast_for_cxx(i0: usize) -> usize {
    NumberObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn bigint_object_check_cast_for_cxx(i0: usize) -> usize {
    BigIntObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn boolean_object_check_cast_for_cxx(i0: usize) -> usize {
    BooleanObject::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn regexp_check_cast_for_cxx(i0: usize) -> usize {
    RegExp::check_cast(Ptr::new(i0 as *mut Value));
    0
}

pub unsafe fn value_number_value_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = Value::number_value(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    rt::c_words::<Maybe<f64>, 2>(r)
}

pub unsafe fn value_integer_value_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = Value::integer_value(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    rt::c_words::<Maybe<isize>, 2>(r)
}

pub unsafe fn value_int32_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::int32_value(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_uint32_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::uint32_value(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_array_index_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_array_index(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Uint32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_equals_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Value::equals(
        rt::this(Ptr::new(i0 as *mut Value)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_strict_equals_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::strict_equals(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn value_same_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::same_value(rt::this(Ptr::new(i0 as *mut Value)), rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn value_type_of_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::type_of(rt::this(Ptr::new(i0 as *mut Value)), Ptr::new(i1 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn value_instance_of_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Value::instance_of(
        rt::this(Ptr::new(i0 as *mut Value)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_get_hash_for_cxx(i0: usize) -> usize {
    let r = Value::get_hash(rt::this(Ptr::new(i0 as *mut Value)));
    r as usize
}

pub unsafe fn object_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::set(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_for_cxx_with_receiver(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_object::Object::set_with_receiver(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
        rt::from_c_words::<MaybeLocal<v8_object::Object>, 1>([i4]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_for_cxx_u32(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::set_u32(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_create_data_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::create_data_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_create_data_property_for_cxx_u32(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::create_data_property_u32(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_construct_for_cxx(i0: usize) -> usize {
    PropertyDescriptor::construct(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    0
}

pub unsafe fn property_descriptor_construct_for_cxx_with_value(i0: usize, i1: usize) -> usize {
    PropertyDescriptor::construct_with_value(
        rt::this(Ptr::new(i0 as *mut PropertyDescriptor)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    0
}

pub unsafe fn property_descriptor_construct_for_cxx_with_value_and_writable(i0: usize, i1: usize, i2: usize) -> usize {
    PropertyDescriptor::construct_with_value_and_writable(
        rt::this(Ptr::new(i0 as *mut PropertyDescriptor)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
        i2 as u8 != 0,
    );
    0
}

pub unsafe fn property_descriptor_construct_for_cxx_with_get(i0: usize, i1: usize, i2: usize) -> usize {
    PropertyDescriptor::construct_with_get(
        rt::this(Ptr::new(i0 as *mut PropertyDescriptor)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn property_descriptor_destroy_for_cxx(i0: usize) -> usize {
    PropertyDescriptor::destroy(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    0
}

pub unsafe fn property_descriptor_value_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::value(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_get_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::get(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_set_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::set(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_has_value_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_value(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_has_get_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_get(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_has_set_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_set(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_writable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::writable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_has_writable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_writable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_set_enumerable_for_cxx(i0: usize, i1: usize) -> usize {
    PropertyDescriptor::set_enumerable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)), i1 as u8 != 0);
    0
}

pub unsafe fn property_descriptor_enumerable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::enumerable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_has_enumerable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_enumerable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_set_configurable_for_cxx(i0: usize, i1: usize) -> usize {
    PropertyDescriptor::set_configurable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)), i1 as u8 != 0);
    0
}

pub unsafe fn property_descriptor_configurable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::configurable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn property_descriptor_has_configurable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_configurable(rt::this(Ptr::new(i0 as *mut PropertyDescriptor)));
    r as usize
}

pub unsafe fn object_define_own_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_object::Object::define_own_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
        i4 as PropertyAttribute,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_define_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::define_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        Ptr::new(i3 as *mut PropertyDescriptor),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_private_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::set_private(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_for_cxx_with_receiver(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::get_with_receiver(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<MaybeLocal<v8_object::Object>, 1>([i3]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_u32(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_try_get_with_no_side_effects_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::try_get_with_no_side_effects(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_private_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_private(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_property_attributes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_property_attributes(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_property_attributes_for_cxx_with_out_attributes(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_object::Object::get_property_attributes_with_out_attributes(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        Ptr::new(i3 as *mut PropertyAttribute),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_own_property_descriptor_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_own_property_descriptor(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_prototype_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_prototype(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_prototype_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::set_prototype(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_find_instance_in_prototype_chain_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::find_instance_in_prototype_chain(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_property_names_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_property_names(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_property_names_for_cxx_with_mode(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
) -> usize {
    let r = v8_object::Object::get_property_names_with_mode(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        KeyCollectionMode::from_raw(i2 as i32),
        i3 as PropertyFilter,
        IndexFilter::from_raw(i4 as i32),
        KeyConversionMode::from_raw(i5 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_own_property_names_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_own_property_names(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_own_property_names_for_cxx_with_filter(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::get_own_property_names_with_filter(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as PropertyFilter,
        KeyConversionMode::from_raw(i3 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn object_object_proto_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::object_proto_to_string(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_constructor_name_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_constructor_name(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_integrity_level_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::set_integrity_level(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        IntegrityLevel::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_delete_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::delete(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_delete_private_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::delete_private(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_private_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_private(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_delete_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::delete_u32(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_u32(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_accessor(
    context: Local<Context>,
    self_: Ptr<v8_object::Object>,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
    setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    attributes: PropertyAttribute,
    replace_on_access: bool,
    getter_side_effect_type: SideEffectType,
    setter_side_effect_type: SideEffectType,
) -> Maybe<bool> {
    let i_isolate = Isolate::Current();
    rt::object!(
        api_scope = EnterV8NoScriptScope::<HandleScope>::construct(
            i_isolate,
            context,
            RuntimeCallCounterId::API_Object_SetAccessor
        )
    );
    if !is_js_object_heap_object(Utils::open_direct_handle_object(self_).deref().base) {
        return just(false);
    }
    let obj = cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(Utils::open_handle_object(self_));
    let info = make_accessor_info(i_isolate, name, getter, setter, data, replace_on_access);
    info.set_getter_side_effect_type(getter_side_effect_type);
    info.set_setter_side_effect_type(setter_side_effect_type);
    if info.is_null() {
        return Maybe::<bool>::new_bool();
    }
    let fast = obj.has_fast_properties();
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    let accessor_name = <DirectHandle<Name>>::with_object(info.name(), i_isolate);
    let attrs = attributes;
    if !JSObject::set_accessor(DirectHandle::from_handle(obj), accessor_name, info, attrs)
        .to_handle_direct_handle_ptr(result.p())
    {
        return Maybe::<bool>::new_bool();
    }
    if is_undefined_object(result.deref_object()) {
        return just(false);
    }
    if fast {
        JSObject::migrate_slow_to_fast(DirectHandle::from_handle(obj), 0, c"APISetAccessor".p());
    }
    just(true)
}

pub unsafe fn object_set_accessor_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    v8_object::Object::set_accessor_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
        rt::from_c_words::<Local<Function>, 1>([i3]),
        i4 as PropertyAttribute,
    );
    0
}

impl v8_object::Object {
    /// Sets a native data property like Template::set_native_data_property, but
    /// this method sets on this object directly.
    pub unsafe fn set_native_data_property(
        &self,
        context: Local<Context>,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
        setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>,
        data: Local<Data>,
        attributes: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) -> Maybe<bool> {
        object_set_accessor(
            context,
            self.p(),
            name,
            getter,
            setter,
            data,
            attributes,
            false,
            getter_side_effect_type,
            setter_side_effect_type,
        )
    }
}

pub unsafe fn object_set_native_data_property_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
) -> usize {
    let r = v8_object::Object::set_native_data_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>>(i3),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>>(i4),
        rt::from_c_words::<Local<Data>, 1>([i5]),
        s0 as PropertyAttribute,
        SideEffectType::from_raw(s1 as i32),
        SideEffectType::from_raw(s2 as i32),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

impl v8_object::Object {
    /// Attempts to create a property with the given name which behaves like a data
    /// property, except that the provided getter is invoked (and provided with the
    /// data value) to supply its value the first time it is read. After the
    /// property is accessed once, it is replaced with an ordinary data property.
    ///
    /// Analogous to Template::set_lazy_data_property.
    pub unsafe fn set_lazy_data_property(
        &self,
        context: Local<Context>,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        attributes: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) -> Maybe<bool> {
        object_set_accessor(
            context,
            self.p(),
            name,
            getter,
            None,
            data,
            attributes,
            true,
            getter_side_effect_type,
            setter_side_effect_type,
        )
    }
}

pub unsafe fn object_set_lazy_data_property_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
) -> usize {
    let r = v8_object::Object::set_lazy_data_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
        i5 as PropertyAttribute,
        SideEffectType::from_raw(s0 as i32),
        SideEffectType::from_raw(s1 as i32),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_own_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_own_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_own_property_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_own_property_u32(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_real_named_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_real_named_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_real_indexed_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_real_indexed_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_real_named_callback_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_real_named_callback_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_named_lookup_interceptor_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::has_named_lookup_interceptor(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_has_indexed_lookup_interceptor_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::has_indexed_lookup_interceptor(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_get_real_named_property_in_prototype_chain_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_real_named_property_in_prototype_chain(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_real_named_property_attributes_in_prototype_chain_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = v8_object::Object::get_real_named_property_attributes_in_prototype_chain(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_real_named_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_real_named_property(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_real_named_property_attributes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_real_named_property_attributes(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn object_clone_for_cxx_with_isolate(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::clone_with_isolate(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_clone_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::clone(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_for_cxx_with_isolate(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_creation_context_with_isolate(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_creation_context(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_checked_for_cxx_with_isolate(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_creation_context_checked_with_isolate(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_checked_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_creation_context_checked(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_aligned_pointer_from_embedder_data_in_creation_context_for_cxx_isolate(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_object::Object::get_aligned_pointer_from_embedder_data_in_creation_context_isolate(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as i32,
        i3 as u16,
    );
    r.raw() as usize
}

pub unsafe fn object_get_aligned_pointer_from_embedder_data_in_creation_context_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = v8_object::Object::get_aligned_pointer_from_embedder_data_in_creation_context(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        i1 as i32,
        i2 as u16,
    );
    r.raw() as usize
}

pub unsafe fn object_get_aligned_pointer_from_embedder_data_in_creation_context_for_cxx_isolate_cpp_heap_pointer_tag(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_object::Object::get_aligned_pointer_from_embedder_data_in_creation_context_isolate_cpp_heap_pointer_tag(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as i32,
        i3 as CppHeapPointerTag,
    );
    r.raw() as usize
}

pub unsafe fn object_get_identity_hash_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_identity_hash(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_is_callable_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_callable(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_is_constructor_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_constructor(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_is_api_wrapper_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_api_wrapper(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_is_undetectable_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_undetectable(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_call_as_function_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_object::Object::call_as_function(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        i3 as i32,
        Ptr::new(i4 as *mut Local<Value>),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_call_as_constructor_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::call_as_constructor(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as i32,
        Ptr::new(i3 as *mut Local<Value>),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

impl Function {
    /// Create a function in the current execution context
    /// for a given FunctionCallback.
    pub unsafe fn make(
        context: Local<Context>,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
    ) -> MaybeLocal<Self> {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let templ = function_template_new(
            i_isolate,
            callback,
            data,
            Local::new(),
            length,
            behavior,
            true,
            Local::new(),
            side_effect_type,
            Ptr::to(&mut span::<CFunction>::new()),
        );
        Utils::to_local_function_template_info(templ).get_function(context)
    }
}

pub unsafe fn function_make_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    let r = Function::make(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        i3 as i32,
        ConstructorBehavior::from_raw(i4 as i32),
        SideEffectType::from_raw(i5 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<Function>, 1>(r);
    w_r[0]
}

pub unsafe fn function_new_instance_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Function::new_instance_with_argc(
        rt::this(Ptr::new(i0 as *mut Function)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as i32,
        Ptr::new(i3 as *mut Local<Value>),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn function_new_instance_with_side_effect_type_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = Function::new_instance_with_side_effect_type(
        rt::this(Ptr::new(i0 as *mut Function)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as i32,
        Ptr::new(i3 as *mut Local<Value>),
        SideEffectType::from_raw(i4 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn function_call_for_cxx_isolate(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    let r = Function::call_isolate(
        rt::this(Ptr::new(i0 as *mut Function)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Context>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
        i4 as i32,
        Ptr::new(i5 as *mut Local<Value>),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_call_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = Function::call(
        rt::this(Ptr::new(i0 as *mut Function)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        i3 as i32,
        Ptr::new(i4 as *mut Local<Value>),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_set_name_for_cxx(i0: usize, i1: usize) -> usize {
    Function::set_name(
        rt::this(Ptr::new(i0 as *mut Function)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn function_get_name_for_cxx(i0: usize) -> usize {
    let r = Function::get_name(rt::this(Ptr::new(i0 as *mut Function)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_inferred_name_for_cxx(i0: usize) -> usize {
    let r = Function::get_inferred_name(rt::this(Ptr::new(i0 as *mut Function)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_debug_name_for_cxx(i0: usize) -> usize {
    let r = Function::get_debug_name(rt::this(Ptr::new(i0 as *mut Function)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_script_origin_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<ScriptOrigin, 40>(
        i0 as *mut ScriptOrigin,
        Function::get_script_origin(rt::this(Ptr::new(i1 as *mut Function))),
    );
    i0
}

impl Function {
    /// Returns zero based line number of function body and
    /// k_line_offset_not_found if no information available.
    pub unsafe fn get_script_line_number(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                Isolate::Current(),
            );
            return Script::get_line_number_script(script, shared.start_position());
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }
}

pub unsafe fn function_get_script_line_number_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_line_number(rt::this(Ptr::new(i0 as *mut Function)));
    r as usize
}

impl Function {
    /// Returns zero based column number of function body and
    /// k_line_offset_not_found if no information available.
    pub unsafe fn get_script_column_number(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                Isolate::Current(),
            );
            return Script::get_column_number_script(script, shared.start_position());
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }
}

pub unsafe fn function_get_script_column_number_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_column_number(rt::this(Ptr::new(i0 as *mut Function)));
    r as usize
}

pub unsafe fn function_get_script_location_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_location(rt::this(Ptr::new(i0 as *mut Function)));
    let w_r = rt::c_words::<Location, 1>(r);
    w_r[0]
}

impl Function {
    /// Returns zero based start position (character offset) of function body and
    /// k_line_offset_not_found if no information available.
    pub unsafe fn get_script_start_position(&self) -> i32 {
        let self_ = Utils::open_direct_handle_function(self.p()).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(self_);
        let shared = func.shared();
        if is_script_heap_object(shared.script()) {
            return shared.start_position();
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }
}

pub unsafe fn function_get_script_start_position_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_start_position(rt::this(Ptr::new(i0 as *mut Function)));
    r as usize
}

pub unsafe fn function_script_id_for_cxx(i0: usize) -> usize {
    let r = Function::script_id(rt::this(Ptr::new(i0 as *mut Function)));
    r as usize
}

pub unsafe fn function_get_bound_function_for_cxx(i0: usize) -> usize {
    let r = Function::get_bound_function(rt::this(Ptr::new(i0 as *mut Function)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_experimental_is_nop_function_for_cxx(i0: usize) -> usize {
    let r = Function::experimental_is_nop_function(rt::this(Ptr::new(i0 as *mut Function)));
    r as usize
}

pub unsafe fn function_function_proto_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Function::function_proto_to_string(
        rt::this(Ptr::new(i0 as *mut Function)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn name_get_identity_hash_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Name::get_identity_hash(rt::this(Ptr::new(i0 as *mut v8_primitive::Name)));
    r as usize
}

pub unsafe fn string_length_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::length(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r as usize
}

pub unsafe fn string_is_one_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_one_byte(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r as usize
}

pub unsafe fn string_contains_only_one_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::contains_only_one_byte(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r as usize
}

pub unsafe fn string_utf8_length_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::utf8_length(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    r as usize
}

pub unsafe fn string_write_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    v8_primitive::String::write(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as u32,
        i3 as u32,
        Ptr::new(i4 as *mut u16),
        i5 as i32,
    );
    0
}

pub unsafe fn string_write_one_byte_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    v8_primitive::String::write_one_byte(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as u32,
        i3 as u32,
        Ptr::new(i4 as *mut u8),
        i5 as i32,
    );
    0
}

pub unsafe fn string_write_utf8_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    let r = v8_primitive::String::write_utf8(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut i8),
        i3 as usize,
        i4 as i32,
        Ptr::new(i5 as *mut usize),
    );
    r as usize
}

pub unsafe fn string_is_external_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_external(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r as usize
}

pub unsafe fn string_is_external_two_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_external_two_byte(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r as usize
}

pub unsafe fn string_is_external_one_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_external_one_byte(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r as usize
}

pub unsafe fn string_internalize_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::internalize_string(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_is_in_string_table_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::is_in_string_table(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    r as usize
}

pub unsafe fn string_verify_external_string_resource_base_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_primitive::String::verify_external_string_resource_base(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut ExternalStringResourceBase),
        StringEncoding::from_raw(i2 as u32),
    );
    0
}

impl ExternalStringResource {
    /// Update {cached_data} with the data from the underlying buffer. This can
    /// be called only for cacheable resources.
    pub unsafe fn update_data_cache(&self) {
        self.m().cached_data = Ptr::new(((*self.p().cast::<Ptr<ExternalStringResourceVtable>>()).data)(self.p().raw()));
    }
}

pub unsafe fn external_string_resource_update_data_cache_for_cxx(i0: usize) -> usize {
    ExternalStringResource::update_data_cache(rt::this(Ptr::new(i0 as *mut ExternalStringResource)));
    0
}

pub unsafe fn external_string_resource_check_cached_data_invariants_for_cxx(i0: usize) -> usize {
    ExternalStringResource::check_cached_data_invariants(rt::this(Ptr::new(i0 as *mut ExternalStringResource)));
    0
}

impl ExternalOneByteStringResource {
    /// Update {cached_data} with the data from the underlying buffer. This can
    /// be called only for cacheable resources.
    pub unsafe fn update_data_cache(&self) {
        self.m().cached_data =
            Ptr::new(((*self.p().cast::<Ptr<ExternalOneByteStringResourceVtable>>()).data)(self.p().raw()));
    }
}

pub unsafe fn external_one_byte_string_resource_update_data_cache_for_cxx(i0: usize) -> usize {
    ExternalOneByteStringResource::update_data_cache(rt::this(Ptr::new(i0 as *mut ExternalOneByteStringResource)));
    0
}

pub unsafe fn external_one_byte_string_resource_check_cached_data_invariants_for_cxx(i0: usize) -> usize {
    ExternalOneByteStringResource::check_cached_data_invariants(rt::this(Ptr::new(
        i0 as *mut ExternalOneByteStringResource,
    )));
    0
}

pub unsafe fn string_get_external_string_resource_base_slow_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::get_external_string_resource_base_slow(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut StringEncoding),
    );
    r.raw() as usize
}

pub unsafe fn string_get_external_string_resource_slow_for_cxx(i0: usize) -> usize {
    let r =
        v8_primitive::String::get_external_string_resource_slow(rt::this(Ptr::new(i0 as *mut v8_primitive::String)));
    r.raw() as usize
}

pub unsafe fn string_get_external_one_byte_string_resource_slow_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::get_external_one_byte_string_resource_slow(rt::this(Ptr::new(
        i0 as *mut v8_primitive::String,
    )));
    r.raw() as usize
}

pub unsafe fn symbol_description_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::description(
        rt::this(Ptr::new(i0 as *mut v8_primitive::Symbol)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn private_name_for_cxx(i0: usize) -> usize {
    let r = Private::name(rt::this(Ptr::new(i0 as *mut Private)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn number_value_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Number::value(rt::this(Ptr::new(i0 as *mut v8_primitive::Number)));
    r.to_bits() as usize
}

pub unsafe fn boolean_value_for_cxx(i0: usize) -> usize {
    let r = Boolean::value(rt::this(Ptr::new(i0 as *mut Boolean)));
    r as usize
}

pub unsafe fn integer_value_for_cxx(i0: usize) -> usize {
    let r = Integer::value(rt::this(Ptr::new(i0 as *mut Integer)));
    r as usize
}

pub unsafe fn int32_value_for_cxx(i0: usize) -> usize {
    let r = Int32::value(rt::this(Ptr::new(i0 as *mut Int32)));
    r as usize
}

pub unsafe fn uint32_value_for_cxx(i0: usize) -> usize {
    let r = Uint32::value(rt::this(Ptr::new(i0 as *mut Uint32)));
    r as usize
}

pub unsafe fn object_internal_field_count_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::internal_field_count(rt::this(Ptr::new(i0 as *mut v8_object::Object)));
    r as usize
}

pub unsafe fn object_slow_get_internal_field_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::slow_get_internal_field(rt::this(Ptr::new(i0 as *mut v8_object::Object)), i1 as i32);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_internal_field_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_object::Object::set_internal_field(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        i1 as i32,
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    0
}

pub unsafe fn object_slow_get_aligned_pointer_from_internal_field_for_cxx_isolate(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_object::Object::slow_get_aligned_pointer_from_internal_field_isolate(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as i32,
        i3 as u16,
    );
    r.raw() as usize
}

pub unsafe fn object_slow_get_aligned_pointer_from_internal_field_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::slow_get_aligned_pointer_from_internal_field(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        i1 as i32,
        i2 as u16,
    );
    r.raw() as usize
}

pub unsafe fn object_slow_get_pointer_from_internal_field_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::slow_get_pointer_from_internal_field(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as i32,
        i3 as CppHeapPointerTag,
    );
    r.raw() as usize
}

pub unsafe fn object_set_aligned_pointer_in_internal_field_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_object::Object::set_aligned_pointer_in_internal_field(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        i1 as i32,
        Ptr::new(i2 as *mut rt::c_void),
        i3 as u16,
    );
    0
}

pub unsafe fn object_set_pointer_in_internal_field_internal_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_object::Object::set_pointer_in_internal_field_internal(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        i1 as i32,
        Ptr::new(i2 as *mut rt::c_void),
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn object_unwrap_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::unwrap_usize(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        rt::from_c_words::<CppHeapPointerTagRange, 1>([i2]),
    );
    r.raw() as usize
}

pub unsafe fn object_wrap_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_object::Object::wrap_usize(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        i2 as CppHeapPointerTag,
        Ptr::new(i3 as *mut rt::c_void),
    );
    0
}

pub unsafe fn object_wrap_global_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_object::Object::wrap_global(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut Local<v8_object::Object>),
        Ptr::new(i2 as *mut ObjectWrappable),
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn object_check_global_wrappable_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::check_global_wrappable(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut Local<v8_object::Object>),
        rt::from_c_words::<CppHeapPointerTagRange, 1>([i2]),
    );
    r as usize
}

pub unsafe fn v8_initialize_platform_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::initialize_platform(Ptr::new(i0 as *mut Platform));
    0
}

pub unsafe fn v8_dispose_platform_for_cxx() -> usize {
    v8_initialization::V8::dispose_platform();
    0
}

impl v8_initialization::V8 {
    /// Checks that the embedder build configuration is compatible with
    /// the V8 binary and if so initializes V8.
    pub unsafe fn initialize_with_build_config(build_config: i32) -> bool {
        let embedder_pointer_compression = (build_config & Self::POINTER_COMPRESSION as i32) != 0;
        if embedder_pointer_compression != true {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side pointer compression is %s while on V8 side it's %s.".p(), rt::va!(if embedder_pointer_compression { c"ENABLED".p() } else { c"DISABLED".p() }, c"ENABLED".p()));
        }
        let embedder_smi_value_size: i32 = if (build_config & Self::_31_BIT_SMIS as i32) != 0 { 31 } else { 32 };
        if embedder_smi_value_size != SMI_VALUE_SIZE {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side Smi value size is %d while on V8 side it's %d.".p(), rt::va!(embedder_smi_value_size, SMI_VALUE_SIZE));
        }
        let embedder_sandbox = (build_config & Self::SANDBOX as i32) != 0;
        if embedder_sandbox != true {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side sandbox is %s while on V8 side it's %s.".p(), rt::va!(if embedder_sandbox { c"ENABLED".p() } else { c"DISABLED".p() }, c"ENABLED".p()));
        }
        let embedder_target_os_is_android = (build_config & Self::TARGET_OS_IS_ANDROID as i32) != 0;
        let v8_target_os_is_android = false;
        if embedder_target_os_is_android != v8_target_os_is_android {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side target OS is %s while on V8 side it's %s.".p(), rt::va!(if embedder_target_os_is_android { c"Android".p() } else { c"not Android".p() }, if v8_target_os_is_android { c"Android".p() } else { c"not Android".p() }));
        }
        let embedder_enable_checks = (build_config & Self::ENABLE_CHECKS as i32) != 0;
        let v8_enable_checks = false;
        if embedder_enable_checks != v8_enable_checks {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side V8_ENABLE_CHECKS is %s while on V8 side it's %s.".p(), rt::va!(if embedder_enable_checks { c"ENABLED".p() } else { c"DISABLED".p() }, if v8_enable_checks { c"ENABLED".p() } else { c"DISABLED".p() }));
        }
        // TODO(ishell, 455600234): check that
        // V8_TARGET_ARCH_ARM64/PPC64/MIPS64/LOONG64 on embedder side matches the ones
        // on V8 side.

        V8::initialize();
        if !is_initialized() {
            // cppgc::initialize_process() has to becalled after V8::Initialize().
            // V8::Initialize() triggers OS::Platform initialization code that is needed
            // by the default page allocator on Fuchsia to allocate memory correctly.
            let object = V8::get_current_platform();
            initialize_process(Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(object.raw())), 0);
        }
        true
    }
}

pub unsafe fn v8_initialize_for_cxx(i0: usize) -> usize {
    let r = v8_initialization::V8::initialize_with_build_config(i0 as i32);
    r as usize
}

pub unsafe fn try_handle_web_assembly_trap_posix_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r =
        try_handle_web_assembly_trap_posix(i0 as i32, Ptr::new(i1 as *mut siginfo_t), Ptr::new(i2 as *mut rt::c_void));
    r as usize
}

/// This function determines whether a memory access violation has been an
/// out-of-bounds memory access in WebAssembly. If so, it will modify the context
/// parameter and add a return address where the execution can continue after the
/// signal handling, and return true. Otherwise, false will be returned.
///
/// The parameters to this function correspond to those passed to a Posix signal
/// handler. Use this function only on Linux and Mac.
///
/// \param sig_code The signal code, e.g. SIGSEGV.
/// \param info A pointer to the siginfo_t struct provided to the signal handler.
/// \param context A pointer to a ucontext_t struct provided to the signal
/// handler.
pub unsafe fn try_handle_web_assembly_trap_posix(
    sig_code: i32,
    info: Ptr<siginfo_t>,
    context: Ptr<rt::c_void>,
) -> bool {
    try_handle_signal(sig_code, info, context)
}

pub unsafe fn v8_get_wasm_memory_reservation_size_in_bytes_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_initialization::V8::get_wasm_memory_reservation_size_in_bytes(
        WasmMemoryType::from_raw(i0 as i32),
        i1 as usize,
    );
    r as usize
}

pub unsafe fn v8_enable_web_assembly_trap_handler_for_cxx(i0: usize) -> usize {
    let r = v8_initialization::V8::enable_web_assembly_trap_handler(i0 as u8 != 0);
    r as usize
}

pub unsafe fn v8_set_fatal_memory_error_callback_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_fatal_memory_error_callback(rt::fn_from_word::<
        Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>,
    >(i0));
    0
}

impl v8_initialization::V8 {
    /// Allows the host application to provide a callback that will be called when
    /// v8 has encountered a fatal failure to allocate memory and is about to
    /// terminate.
    pub unsafe fn set_fatal_memory_error_callback(
        oom_error_callback: Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>,
    ) {
        *G_OOM_ERROR_CALLBACK.p().m() = oom_error_callback;
    }

    /// Allows the host application to provide a callback which can be used
    /// as a source of entropy for random number generators.
    pub unsafe fn set_entropy_source(entropy_source: Option<unsafe extern "C" fn(*mut u8, usize) -> bool>) {
        RandomNumberGenerator::set_entropy_source(entropy_source);
    }
}

pub unsafe fn v8_set_entropy_source_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_entropy_source(
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut u8, usize) -> bool>>(i0),
    );
    0
}

pub unsafe fn v8_set_return_address_location_resolver_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_return_address_location_resolver(rt::fn_from_word::<
        Option<unsafe extern "C" fn(usize) -> usize>,
    >(i0));
    0
}

impl v8_initialization::V8 {
    /// Allows the host application to provide a callback that allows v8 to
    /// cooperate with a profiler that rewrites return addresses on stack.
    pub unsafe fn set_return_address_location_resolver(
        return_address_resolver: Option<unsafe extern "C" fn(usize) -> usize>,
    ) {
        frames::StackFrame::set_return_address_location_resolver(return_address_resolver);
    }
}

pub unsafe fn v8_dispose_for_cxx() -> usize {
    let r = v8_initialization::V8::dispose();
    r as usize
}

pub unsafe fn shared_memory_statistics_construct_for_cxx(i0: usize) -> usize {
    SharedMemoryStatistics::construct(rt::this(Ptr::new(i0 as *mut SharedMemoryStatistics)));
    0
}

pub unsafe fn heap_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapStatistics::construct(rt::this(Ptr::new(i0 as *mut HeapStatistics)));
    0
}

pub unsafe fn heap_space_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapSpaceStatistics::construct(rt::this(Ptr::new(i0 as *mut HeapSpaceStatistics)));
    0
}

pub unsafe fn heap_object_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapObjectStatistics::construct(rt::this(Ptr::new(i0 as *mut HeapObjectStatistics)));
    0
}

pub unsafe fn heap_code_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapCodeStatistics::construct(rt::this(Ptr::new(i0 as *mut HeapCodeStatistics)));
    0
}

pub unsafe fn v8_initialize_icu_for_cxx(i0: usize) -> usize {
    let r = v8_initialization::V8::initialize_icu(Ptr::new(i0 as *mut i8));
    r as usize
}

pub unsafe fn v8_initialize_icu_default_location_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_initialization::V8::initialize_icu_default_location(Ptr::new(i0 as *mut i8), Ptr::new(i1 as *mut i8));
    r as usize
}

pub unsafe fn v8_initialize_external_startup_data_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::initialize_external_startup_data(Ptr::new(i0 as *mut i8));
    0
}

pub unsafe fn v8_initialize_external_startup_data_from_file_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::initialize_external_startup_data_from_file(Ptr::new(i0 as *mut i8));
    0
}

pub unsafe fn v8_get_version_for_cxx() -> usize {
    let r = v8_initialization::V8::get_version();
    r.raw() as usize
}

pub unsafe fn v8_get_sandbox_address_space_for_cxx() -> usize {
    let r = v8_initialization::V8::get_sandbox_address_space();
    r.raw() as usize
}

pub unsafe fn v8_get_sandbox_size_in_bytes_for_cxx() -> usize {
    let r = v8_initialization::V8::get_sandbox_size_in_bytes();
    r as usize
}

pub unsafe fn v8_get_sandbox_reservation_size_in_bytes_for_cxx() -> usize {
    let r = v8_initialization::V8::get_sandbox_reservation_size_in_bytes();
    r as usize
}

pub unsafe fn v8_set_in_sandbox_allocator_for_cxx(i0: usize, i1: usize) -> usize {
    v8_initialization::V8::set_in_sandbox_allocator(rt::from_c_words::<shared_ptr<Allocator>, 2>([i0, i1]));
    0
}

pub unsafe fn v8_get_sandbox_mode_for_cxx() -> usize {
    let r = v8_initialization::V8::get_sandbox_mode();
    let w_r = rt::c_words::<SandboxMode, 1>(r);
    w_r[0]
}

pub unsafe fn v8_is_sandbox_configured_securely_for_cxx() -> usize {
    let r = v8_initialization::V8::is_sandbox_configured_securely();
    r as usize
}

pub unsafe fn v8_get_shared_memory_statistics_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::get_shared_memory_statistics(Ptr::new(i0 as *mut SharedMemoryStatistics));
    0
}

pub unsafe fn context_make_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
) -> usize {
    let r = Context::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ExtensionConfiguration),
        rt::from_c_words::<MaybeLocal<ObjectTemplate>, 1>([i2]),
        rt::from_c_words::<MaybeLocal<Value>, 1>([i3]),
        rt::from_c_words::<DeserializeInternalFieldsCallback, 2>([i4, i5]),
        Ptr::new(s0 as *mut MicrotaskQueue),
        rt::from_c_words::<DeserializeContextDataCallback, 2>([s1, s2]),
        rt::from_c_words::<DeserializeAPIWrapperCallback, 2>([s3, s4]),
    );
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn context_from_snapshot_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
) -> usize {
    let r = Context::from_snapshot(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        rt::from_c_words::<DeserializeInternalFieldsCallback, 2>([i2, i3]),
        Ptr::new(i4 as *mut ExtensionConfiguration),
        rt::from_c_words::<MaybeLocal<Value>, 1>([i5]),
        Ptr::new(s0 as *mut MicrotaskQueue),
        rt::from_c_words::<DeserializeContextDataCallback, 2>([s1, s2]),
        rt::from_c_words::<DeserializeAPIWrapperCallback, 2>([s3, s4]),
    );
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn context_new_remote_context_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Context::new_remote_context(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<ObjectTemplate>, 1>([i1]),
        rt::from_c_words::<MaybeLocal<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn context_set_security_token_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_security_token(rt::this(Ptr::new(i0 as *mut Context)), rt::from_c_words::<Local<Value>, 1>([i1]));
    0
}

pub unsafe fn context_use_default_security_token_for_cxx(i0: usize) -> usize {
    Context::use_default_security_token(rt::this(Ptr::new(i0 as *mut Context)));
    0
}

pub unsafe fn context_get_security_token_for_cxx(i0: usize) -> usize {
    let r = Context::get_security_token(rt::this(Ptr::new(i0 as *mut Context)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

impl ObjectVisitorDeepFreezer {
    #[inline]
    pub unsafe fn freeze_embedder_object_and_visit_children(&self, obj: DirectHandle<JSObject>) -> bool {
        rt::scoped!(
            LocalVector<v8_object::Object>,
            children = LocalVector::<v8_object::Object>::new(self.isolate.cast())
        );
        if !((*self.delegate.cast::<Ptr<DeepFreezeDelegateVtable>>()).freeze_embedder_object_and_get_children)(
            self.delegate.raw(),
            rt::same_bytes(Utils::to_local_js_object(obj)),
            children.p().raw(),
        ) {
            return false;
        }
        let begin = children.begin();
        let end = children.end();
        while !begin.eq(end.p()) {
            let child = *begin.deref();
            if !self.visit_object(Utils::open_direct_handle::<_, JSReceiver, Handle_2<JSReceiver>>(child).deref().base)
            {
                return false;
            }
            begin.inc();
        }
        true
    }
}

pub unsafe fn context_deep_freeze_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::deep_freeze(rt::this(Ptr::new(i0 as *mut Context)), Ptr::new(i1 as *mut DeepFreezeDelegate));
    let w_r = rt::c_words::<MaybeVoid, 1>(r);
    w_r[0]
}

pub unsafe fn context_get_microtask_queue_for_cxx(i0: usize) -> usize {
    let r = Context::get_microtask_queue(rt::this(Ptr::new(i0 as *mut Context)));
    r.raw() as usize
}

pub unsafe fn context_set_microtask_queue_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_microtask_queue(rt::this(Ptr::new(i0 as *mut Context)), Ptr::new(i1 as *mut MicrotaskQueue));
    0
}

pub unsafe fn context_global_for_cxx(i0: usize) -> usize {
    let r = Context::global(rt::this(Ptr::new(i0 as *mut Context)));
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn context_detach_global_for_cxx(i0: usize) -> usize {
    Context::detach_global(rt::this(Ptr::new(i0 as *mut Context)));
    0
}

pub unsafe fn context_get_extras_binding_object_for_cxx(i0: usize) -> usize {
    let r = Context::get_extras_binding_object(rt::this(Ptr::new(i0 as *mut Context)));
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn context_allow_code_generation_from_strings_for_cxx(i0: usize, i1: usize) -> usize {
    Context::allow_code_generation_from_strings(rt::this(Ptr::new(i0 as *mut Context)), i1 as u8 != 0);
    0
}

pub unsafe fn context_is_code_generation_from_strings_allowed_for_cxx(i0: usize) -> usize {
    let r = Context::is_code_generation_from_strings_allowed(rt::this(Ptr::new(i0 as *mut Context)));
    r as usize
}

pub unsafe fn context_set_error_message_for_code_generation_from_strings_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_error_message_for_code_generation_from_strings(
        rt::this(Ptr::new(i0 as *mut Context)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn context_set_error_message_for_wasm_code_generation_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_error_message_for_wasm_code_generation(
        rt::this(Ptr::new(i0 as *mut Context)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

impl Context {
    pub unsafe fn set_abort_script_execution(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>,
    ) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        if callback.is_none() {
            context.set_script_execution_callback(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base,
            ));
        } else {
            let foreign = from_c_data(i_isolate, callback);
            context.set_script_execution_callback(foreign.deref().base);
        }
    }
}

pub unsafe fn context_set_abort_script_execution_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_abort_script_execution(
        rt::this(Ptr::new(i0 as *mut Context)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>>(i1),
    );
    0
}

impl Context {
    pub unsafe fn set_temporal_host_system_utc_epoch_nanoseconds_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64) -> isize>,
    ) {
        let context = Utils::open_direct_handle_context(self.p());
        let i_isolate = Isolate::Current();
        if callback.is_none() {
            context.set_temporal_get_epoch_nanoseconds_callback(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base,
            ));
        } else {
            let foreign = from_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(i_isolate, callback);
            context.set_temporal_get_epoch_nanoseconds_callback(foreign.deref().base);
        }
    }
}

pub unsafe fn context_set_temporal_host_system_utc_epoch_nanoseconds_callback_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_temporal_host_system_utc_epoch_nanoseconds_callback(
        rt::this(Ptr::new(i0 as *mut Context)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64) -> isize>>(i1),
    );
    0
}

pub unsafe fn context_set_promise_hooks_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    Context::set_promise_hooks(
        rt::this(Ptr::new(i0 as *mut Context)),
        rt::from_c_words::<Local<Function>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
        rt::from_c_words::<Local<Function>, 1>([i3]),
        rt::from_c_words::<Local<Function>, 1>([i4]),
    );
    0
}

pub unsafe fn context_has_template_literal_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::has_template_literal_object(
        rt::this(Ptr::new(i0 as *mut Context)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn recorder_get_context_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        Recorder::get_context(Ptr::new(i0 as *mut v8_isolate::Isolate), rt::from_c_words::<RecorderContextId, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn recorder_get_context_id_for_cxx(i0: usize) -> usize {
    let r = Recorder::get_context_id(rt::from_c_words::<Local<Context>, 1>([i0]));
    let w_r = rt::c_words::<RecorderContextId, 1>(r);
    w_r[0]
}

pub unsafe fn long_task_stats_get_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<LongTaskStats, 32>(
        i0 as *mut LongTaskStats,
        LongTaskStats::get(Ptr::new(i1 as *mut v8_isolate::Isolate)),
    );
    i0
}

pub unsafe fn context_get_data_from_snapshot_once_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::get_data_from_snapshot_once(rt::this(Ptr::new(i0 as *mut Context)), i1 as usize);
    r.raw() as usize
}

pub unsafe fn object_template_new_instance_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ObjectTemplate::new_instance(
        rt::this(Ptr::new(i0 as *mut ObjectTemplate)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_template_check_cast_for_cxx(i0: usize) -> usize {
    ObjectTemplate::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn dictionary_template_check_cast_for_cxx(i0: usize) -> usize {
    DictionaryTemplate::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn function_template_check_cast_for_cxx(i0: usize) -> usize {
    FunctionTemplate::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn signature_check_cast_for_cxx(i0: usize) -> usize {
    Signature::check_cast(Ptr::new(i0 as *mut Data));
    0
}

pub unsafe fn function_template_get_function_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FunctionTemplate::get_function(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Function>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_new_remote_instance_for_cxx(i0: usize) -> usize {
    let r = FunctionTemplate::new_remote_instance(rt::this(Ptr::new(i0 as *mut FunctionTemplate)));
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_has_instance_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FunctionTemplate::has_instance(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn function_template_is_leaf_template_for_api_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FunctionTemplate::is_leaf_template_for_api_object(
        rt::this(Ptr::new(i0 as *mut FunctionTemplate)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn object_template_seal_and_prepare_for_promotion_to_read_only_for_cxx(i0: usize) -> usize {
    ObjectTemplate::seal_and_prepare_for_promotion_to_read_only(rt::this(Ptr::new(i0 as *mut ObjectTemplate)));
    0
}

pub unsafe fn function_template_seal_and_prepare_for_promotion_to_read_only_for_cxx(i0: usize) -> usize {
    FunctionTemplate::seal_and_prepare_for_promotion_to_read_only(rt::this(Ptr::new(i0 as *mut FunctionTemplate)));
    0
}

pub unsafe fn external_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = External::make(Ptr::new(i0 as *mut v8_isolate::Isolate), Ptr::new(i1 as *mut rt::c_void), i2 as u16);
    let w_r = rt::c_words::<Local<External>, 1>(r);
    w_r[0]
}

pub unsafe fn external_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = External::value(rt::this(Ptr::new(i0 as *mut External)), i1 as u16);
    r.raw() as usize
}

pub unsafe fn cpp_heap_external_new_impl_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = CppHeapExternal::new_impl(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut rt::c_void),
        i2 as CppHeapPointerTag,
    );
    let w_r = rt::c_words::<Local<CppHeapExternal>, 1>(r);
    w_r[0]
}

pub unsafe fn cpp_heap_external_value_impl_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = CppHeapExternal::value_impl(
        rt::this(Ptr::new(i0 as *mut CppHeapExternal)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<CppHeapPointerTagRange, 1>([i2]),
    );
    r.raw() as usize
}

pub unsafe fn string_new_from_utf8_literal_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_utf8_literal_str(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut i8),
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_from_utf8_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_utf8(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut i8),
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_from_one_byte_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_one_byte(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut u8),
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_from_two_byte_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_two_byte(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut u16),
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_concat_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_primitive::String::concat(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_external_two_byte_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::new_external_two_byte(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ExternalStringResource),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

impl v8_primitive::String {
    /// Creates a new external string using the data defined in the given
    /// resource. When the external string is no longer live on V8's heap the
    /// resource will be disposed by calling its Dispose method. The caller of
    /// this function should not otherwise delete or modify the resource. Neither
    /// should the underlying buffer be deallocated or modified except through the
    /// destructor of the external string resource.
    pub unsafe fn new_external_two_byte(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) -> MaybeLocal<Self> {
        check!(
            !resource.is_null()
                && !Ptr::new(((*resource.cast::<Ptr<ExternalStringResourceVtable>>()).data)(resource.raw())).is_null(),
            c"resource && resource->data()"
        );
        // TODO(dcarney): throw a context free exception.
        if ((*resource.cast::<Ptr<ExternalStringResourceVtable>>()).length)(resource.raw())
            > String::MAX_LENGTH as usize
        {
            return MaybeLocal::new();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if ((*resource.cast::<Ptr<ExternalStringResourceVtable>>()).length)(resource.raw()) > 0 {
            let string = <DirectHandle<String>>::from_handle(
                i_isolate.factory().new_external_string_from_two_byte(resource).to_handle_checked(),
            );
            MaybeLocal::from_local(Utils::to_local_string(string))
        } else {
            // The resource isn't going to be used, free it immediately.
            ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
                resource.raw() as *mut ExternalStringResourceBase,
                v8_isolate.raw(),
            );
            ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).dispose)(
                resource.raw() as *mut ExternalStringResourceBase
            );
            MaybeLocal::from_local(Utils::to_local::<InternalizedString, _, Self>(i_isolate.factory().empty_string()))
        }
    }
}

pub unsafe fn string_new_external_one_byte_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::new_external_one_byte(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut ExternalOneByteStringResource),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

impl v8_primitive::String {
    /// Creates a new external string using the one-byte data defined in the given
    /// resource. When the external string is no longer live on V8's heap the
    /// resource will be disposed by calling its Dispose method. The caller of
    /// this function should not otherwise delete or modify the resource. Neither
    /// should the underlying buffer be deallocated or modified except through the
    /// destructor of the external string resource.
    pub unsafe fn new_external_one_byte(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> MaybeLocal<Self> {
        check_not_null!(resource, c"(resource) != nullptr");
        // TODO(dcarney): throw a context free exception.
        if ((*resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).length)(resource.raw())
            > String::MAX_LENGTH as usize
        {
            return MaybeLocal::new();
        }
        let i_isolate = v8_isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if ((*resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).length)(resource.raw()) == 0 {
            // The resource isn't going to be used, free it immediately.
            ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unaccount)(
                resource.raw() as *mut ExternalStringResourceBase,
                v8_isolate.raw(),
            );
            ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).dispose)(
                resource.raw() as *mut ExternalStringResourceBase
            );
            return MaybeLocal::from_local(Utils::to_local::<InternalizedString, _, Self>(
                i_isolate.factory().empty_string(),
            ));
        }
        check_not_null!(
            Ptr::new(((*resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).data)(resource.raw())),
            c"(resource->data()) != nullptr"
        );
        let string = <DirectHandle<String>>::from_handle(
            i_isolate.factory().new_external_string_from_one_byte(resource).to_handle_checked(),
        );
        MaybeLocal::from_local(Utils::to_local_string(string))
    }
}

pub unsafe fn string_make_external_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::make_external(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut ExternalStringResource),
    );
    r as usize
}

impl v8_primitive::String {
    /// Associate an external string resource with this string by transforming it
    /// in place so that existing references to this string in the JavaScript heap
    /// will use the external string resource. The external string resource's
    /// character contents need to be equivalent to this string.
    /// Returns true if the string has been changed to be an external string.
    /// The string is not modified if the operation fails. See new_external for
    /// information on the lifetime of the resource.
    pub unsafe fn make_external_isolate(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) -> bool {
        let i_isolate = isolate.cast::<Isolate>();
        let mut obj = Utils::open_direct_handle_string(self.p());
        if is_thin_string_heap_object(obj.deref().base) {
            obj = <DirectHandle<String>>::from_direct_handle_internalized_string(direct_handle_tagged(
                cast::<ThinString, String, _, Tagged<ThinString>>(obj.deref()).actual(),
                i_isolate,
            ));
        }
        if !obj.supports_externalization(StringEncoding::TWO_BYTE_ENCODING) {
            return false;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        check!(
            !resource.is_null()
                && !Ptr::new(((*resource.cast::<Ptr<ExternalStringResourceVtable>>()).data)(resource.raw())).is_null(),
            c"resource && resource->data()"
        );
        let result = String::make_external(i_isolate, obj, resource);
        result
    }
}

pub unsafe fn string_make_external_for_cxx_isolate(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_primitive::String::make_external_isolate(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut ExternalStringResource),
    );
    r as usize
}

pub unsafe fn string_make_external_for_cxx_external_one_byte_string_resource(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::make_external_external_one_byte_string_resource(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut ExternalOneByteStringResource),
    );
    r as usize
}

impl v8_primitive::String {
    /// Associate an external string resource with this string by transforming it
    /// in place so that existing references to this string in the JavaScript heap
    /// will use the external string resource. The external string resource's
    /// character contents need to be equivalent to this string.
    /// Returns true if the string has been changed to be an external string.
    /// The string is not modified if the operation fails. See new_external for
    /// information on the lifetime of the resource.
    pub unsafe fn make_external_isolate_external_one_byte_string_resource(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> bool {
        let i_isolate = isolate.cast::<Isolate>();
        let mut obj = Utils::open_direct_handle_string(self.p());
        if is_thin_string_heap_object(obj.deref().base) {
            obj = <DirectHandle<String>>::from_direct_handle_internalized_string(direct_handle_tagged(
                cast::<ThinString, String, _, Tagged<ThinString>>(obj.deref()).actual(),
                i_isolate,
            ));
        }
        if !obj.supports_externalization(StringEncoding::ONE_BYTE_ENCODING) {
            return false;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        check!(
            !resource.is_null()
                && !Ptr::new(((*resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).data)(resource.raw()))
                    .is_null(),
            c"resource && resource->data()"
        );
        let result = String::make_external_external_one_byte_string_resource(i_isolate, obj, resource);
        result
    }
}

pub unsafe fn string_make_external_for_cxx_isolate_external_one_byte_string_resource(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = v8_primitive::String::make_external_isolate_external_one_byte_string_resource(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut ExternalOneByteStringResource),
    );
    r as usize
}

pub unsafe fn string_can_make_external_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::can_make_external(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        StringEncoding::from_raw(i1 as u32),
    );
    r as usize
}

pub unsafe fn string_string_equals_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::string_equals(
        rt::this(Ptr::new(i0 as *mut v8_primitive::String)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn object_make_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::make(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_make_for_cxx_with_prototype_or_null(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = v8_object::Object::make_with_prototype_or_null(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Value>, 1>([i1]),
        Ptr::new(i2 as *mut Local<v8_primitive::Name>),
        Ptr::new(i3 as *mut Local<Value>),
        i4 as usize,
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn number_object_make_for_cxx(i0: usize, f0: usize) -> usize {
    let r = NumberObject::make(Ptr::new(i0 as *mut v8_isolate::Isolate), f64::from_bits(f0 as u64));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn number_object_value_of_for_cxx(i0: usize) -> usize {
    let r = NumberObject::value_of(rt::this(Ptr::new(i0 as *mut NumberObject)));
    r.to_bits() as usize
}

pub unsafe fn bigint_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = BigIntObject::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as isize);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_object_value_of_for_cxx(i0: usize) -> usize {
    let r = BigIntObject::value_of(rt::this(Ptr::new(i0 as *mut BigIntObject)));
    let w_r = rt::c_words::<Local<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn boolean_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = BooleanObject::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as u8 != 0);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn boolean_object_value_of_for_cxx(i0: usize) -> usize {
    let r = BooleanObject::value_of(rt::this(Ptr::new(i0 as *mut BooleanObject)));
    r as usize
}

pub unsafe fn string_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = StringObject::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn string_object_value_of_for_cxx(i0: usize) -> usize {
    let r = StringObject::value_of(rt::this(Ptr::new(i0 as *mut StringObject)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = SymbolObject::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::Symbol>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_object_value_of_for_cxx(i0: usize) -> usize {
    let r = SymbolObject::value_of(rt::this(Ptr::new(i0 as *mut SymbolObject)));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn date_make_for_cxx(i0: usize, f0: usize) -> usize {
    let r = Date::make(rt::from_c_words::<Local<Context>, 1>([i0]), f64::from_bits(f0 as u64));
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn date_parse_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Date::parse(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn date_value_of_for_cxx(i0: usize) -> usize {
    let r = Date::value_of(rt::this(Ptr::new(i0 as *mut Date)));
    r.to_bits() as usize
}

pub unsafe fn date_to_iso_string_for_cxx(i0: usize) -> usize {
    let r = Date::to_iso_string(rt::this(Ptr::new(i0 as *mut Date)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn date_to_utc_string_for_cxx(i0: usize) -> usize {
    let r = Date::to_utc_string(rt::this(Ptr::new(i0 as *mut Date)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = RegExp::make(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as RegExpFlags,
    );
    let w_r = rt::c_words::<MaybeLocal<RegExp>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_new_with_backtrack_limit_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = RegExp::new_with_backtrack_limit(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as RegExpFlags,
        i3 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<RegExp>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_get_source_for_cxx(i0: usize) -> usize {
    let r = RegExp::get_source(rt::this(Ptr::new(i0 as *mut RegExp)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_get_flags_for_cxx(i0: usize) -> usize {
    let r = RegExp::get_flags(rt::this(Ptr::new(i0 as *mut RegExp)));
    r as usize
}

pub unsafe fn regexp_exec_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = RegExp::exec_(
        rt::this(Ptr::new(i0 as *mut RegExp)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_exec_v2_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = RegExp::exec_v2(
        rt::this(Ptr::new(i0 as *mut RegExp)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn array_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Array::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as i32);
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn array_make_for_cxx_value(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Array::make_value(Ptr::new(i0 as *mut v8_isolate::Isolate), Ptr::new(i1 as *mut Local<Value>), i2 as usize);
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

impl Array {
    /// Creates a JavaScript array from a provided callback.
    ///
    /// \param context The v8::Context to create the array in.
    /// \param length The length of the array to be created.
    /// \param next_value_callback The callback that is invoked to retrieve
    ///    elements for the array. The embedder can signal that the array
    ///    initialization should be aborted by throwing an exception and returning
    ///    an empty MaybeLocal.
    /// \returns The v8::Array if all elements were constructed successfully and an
    ///    empty MaybeLocal otherwise.
    pub unsafe fn make_context(
        context: Local<Context>,
        length: usize,
        next_value_callback: Ptr<function_11_2<u64>>,
    ) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Array_New));
        let i_isolate = api_scope.i_isolate();
        let factory = i_isolate.factory();
        let len = length as u32;
        let backing = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut value = Local::<Value>::new();
        for i in 0..len {
            let maybe_value = next_value_callback.call::<MaybeLocal<Value>>();
            // The embedder may signal to abort creation on exception via an empty
            // local.
            if !maybe_value.to_local(value.p()) {
                check!(i_isolate.has_exception(), c"i_isolate->has_exception()");
                return MaybeLocal::new();
            }
            backing.set_value(i, Utils::open_direct_handle_data(value.deref().cast()).deref_object(), DEFAULT_MODE);
        }
        MaybeLocal::from_local(api_scope.escape::<Self>(Utils::to_local::<JSArray, _, Self>(
            factory.new_js_array_with_elements_u32(
                DirectHandle::from_direct_handle_fixed_array(backing),
                ElementsKind::PACKED_ELEMENTS,
                len,
                AllocationType::Young,
            ),
        )))
    }
}

pub unsafe fn array_make_for_cxx_context(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Array::make_context(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as usize,
        Ptr::new(i2 as *mut function_11_2<u64>),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn array_length_for_cxx(i0: usize) -> usize {
    let r = Array::length(rt::this(Ptr::new(i0 as *mut Array)));
    r as usize
}

pub unsafe fn fast_iterate_array(
    array: DirectHandle<JSArray>,
    isolate: Ptr<Isolate>,
    callback: Option<unsafe extern "C" fn(u32, u64, *mut rt::c_void) -> i32>,
    callback_data: Ptr<rt::c_void>,
) -> FastIterateResult {
    // Instead of relying on callers to check condition, this function returns
    // {SlowPath} for situations it can't handle.
    if !can_use_fast_iteration(isolate, array) {
        return FastIterateResult::SlowPath;
    }
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    let length = get_length(array.deref());
    if length == 0 {
        return FastIterateResult::Finished;
    }
    match array.get_elements_kind() {
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => {
            let elements = <DirectHandle<FixedArray>>::with_object(
                cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()),
                isolate,
            );
            let mut i: u32 = 0;
            let mut should_exit = !(i < length);
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < length
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let element =
                            DirectHandle::<Object, Handle<Object>>::with_object_object(elements.get(i), isolate);
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(element)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::HOLEY_SMI_ELEMENTS
        | ElementsKind::HOLEY_FROZEN_ELEMENTS
        | ElementsKind::HOLEY_SEALED_ELEMENTS
        | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
        | ElementsKind::HOLEY_ELEMENTS => {
            let elements = <DirectHandle<FixedArray>>::with_object(
                cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()),
                isolate,
            );
            let mut i: u32 = 0;
            let mut should_exit = !(i < length);
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < length
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let element =
                            DirectHandle::<Object, Handle<Object>>::with_object_object(elements.get(i), isolate);
                        let value: DirectHandle<Object, Handle<Object>> = if is_the_hole_object(element.deref_object())
                        {
                            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            )
                        } else {
                            element
                        };
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::HOLEY_DOUBLE_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS => {
            let elements = <DirectHandle<FixedDoubleArray>>::with_object(
                cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements()),
                isolate,
            );
            let mut i: u32 = 0;
            let mut should_exit = !(i < length);
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < length
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let value: DirectHandle<Object, Handle<Object>> = if elements.is_the_hole(i) {
                            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            )
                        } else if elements.is_undefined(i) {
                            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                                isolate.factory().undefined_value(),
                            )
                        } else {
                            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                                isolate.factory().new_number_young(elements.get_scalar(i)),
                            )
                        };
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::DICTIONARY_ELEMENTS => {
            rt::scoped!(vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>, sorted = vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::new());
            let dict = <DirectHandle<NumberDictionary>>::with_object(array.element_dictionary(), isolate);
            let roots = ReadOnlyRoots::from_isolate(isolate);
            sorted.reserve(dict.number_of_elements() as usize);
            let range = dict.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let mut i = begin.deref();
                    let key = dict.key_at::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }>(i);
                    if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, key) {
                        break 'next;
                    }
                    let index: u32 = rt::f64_to_u32(Object::number_value(cast::<Number, Object, _, _>(key)));
                    sorted.push_back_move(FastIterateArrayEntry { index, entry: i });
                }
                begin.inc();
            }
            sort_with_comp_2::<
                _,
                FastIterateArrayEntry,
                Ptr<FastIterateArrayEntry>,
                __unwrap_iter_impl<__wrap_iter<Ptr<FastIterateArrayEntry>>>,
            >(
                sorted.begin_mut(),
                sorted.end_mut(),
                |a: FastIterateArrayEntry, b: FastIterateArrayEntry| a.index < b.index,
            );
            let mut i: usize = 0;
            let mut should_exit = !(i < sorted.size());
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < sorted.size()
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let entry = sorted.index_mut(i);
                        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            dict.value_at(entry.entry),
                            isolate,
                        );
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            entry.index,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data.raw(),
                        ));
                        if !matches!(result, CallbackResult::Continue) {
                            return FastIterateResult::from_raw(result as i32);
                        }
                        i += 1;
                    }
                }
                for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
            }
            FastIterateResult::Finished
        }
        ElementsKind::NO_ELEMENTS => FastIterateResult::Finished,
        ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
            // Probably not worth implementing. Take the slow path.
            FastIterateResult::SlowPath
        }
        ElementsKind::WASM_ARRAY_ELEMENTS
        | ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
        | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
        | ElementsKind::UINT8_ELEMENTS
        | ElementsKind::INT8_ELEMENTS
        | ElementsKind::UINT16_ELEMENTS
        | ElementsKind::INT16_ELEMENTS
        | ElementsKind::UINT32_ELEMENTS
        | ElementsKind::INT32_ELEMENTS
        | ElementsKind::BIGUINT64_ELEMENTS
        | ElementsKind::BIGINT64_ELEMENTS
        | ElementsKind::UINT8_CLAMPED_ELEMENTS
        | ElementsKind::FLOAT32_ELEMENTS
        | ElementsKind::FLOAT64_ELEMENTS
        | ElementsKind::FLOAT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
        | ElementsKind::RAB_GSAB_INT8_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
        | ElementsKind::RAB_GSAB_INT16_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
        | ElementsKind::RAB_GSAB_INT32_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
        | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
        | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
            // These are never used by v8::Array instances.
            unreachable!()
        }
    }
}

impl Array {
    /// Calls {callback} for every element of this array, passing {callback_data}
    /// as its {data} parameter.
    /// This function will typically be faster than calling {Get()} repeatedly.
    /// As a consequence of being optimized for low overhead, the provided
    /// callback must adhere to the following restrictions:
    /// - It must not modify the array being iterated.
    /// - It must not call back into V8 to execute JavaScript.
    ///
    /// Returns {Nothing} on exception; use a {TryCatch} to catch and handle this
    /// exception.
    /// When the {callback} returns {Exception}, iteration is terminated
    /// immediately, returning {Nothing}. By returning {Break}, the callback
    /// can request non-exceptional early termination of the iteration.
    pub unsafe fn iterate(
        &self,
        context: Local<Context>,
        callback: Option<unsafe extern "C" fn(u32, u64, *mut rt::c_void) -> i32>,
        callback_data: Ptr<rt::c_void>,
    ) -> MaybeVoid {
        let array = Utils::open_direct_handle_array(self.p());
        let isolate = Isolate::Current();
        let fast_result = fast_iterate_array(array, isolate, callback, callback_data);
        if matches!(fast_result, FastIterateResult::Exception) {
            return MaybeVoid::new();
        }
        // Early breaks and completed iteration both return successfully.
        if !matches!(fast_result, FastIterateResult::SlowPath) {
            return just_void();
        }
        // Slow path: retrieving elements could have side effects.
        rt::object!(
            api_scope =
                EnterV8Scope::<HandleScope>::construct(isolate, context, RuntimeCallCounterId::API_Array_Iterate)
        );
        let mut i: u32 = 0;
        while i < get_length(array.deref()) {
            let mut element = DirectHandle::<Object, Handle<Object>>::new();
            if !JSReceiver::get_element(isolate, DirectHandle::from_direct_handle_js_array(array), i)
                .to_handle_direct_handle_direct_handle_ptr(element.p())
            {
                return MaybeVoid::new();
            }
            let result = CallbackResult::from_raw(rt::known(callback)(
                i,
                rt::same_bytes(Utils::to_local_object(element)),
                callback_data.raw(),
            ));
            if matches!(result, CallbackResult::Exception) {
                return MaybeVoid::new();
            }
            if matches!(result, CallbackResult::Break) {
                return just_void();
            }
            i += 1;
        }
        just_void()
    }
}

pub unsafe fn array_iterate_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Array::iterate(
        rt::this(Ptr::new(i0 as *mut Array)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u32, u64, *mut rt::c_void) -> i32>>(i2),
        Ptr::new(i3 as *mut rt::c_void),
    );
    let w_r = rt::c_words::<MaybeVoid, 1>(r);
    w_r[0]
}

pub unsafe fn typecheck_witness_construct_for_cxx(i0: usize, i1: usize) -> usize {
    TypecheckWitness::construct(
        rt::this(Ptr::new(i0 as *mut TypecheckWitness)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn typecheck_witness_update_for_cxx(i0: usize, i1: usize) -> usize {
    TypecheckWitness::update(
        rt::this(Ptr::new(i0 as *mut TypecheckWitness)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    0
}

pub unsafe fn map_make_for_cxx(i0: usize) -> usize {
    let r = Map::make(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<Map>, 1>(r);
    w_r[0]
}

pub unsafe fn map_size_for_cxx(i0: usize) -> usize {
    let r = Map::size(rt::this(Ptr::new(i0 as *mut Map)));
    r as usize
}

pub unsafe fn map_clear_for_cxx(i0: usize) -> usize {
    Map::clear(rt::this(Ptr::new(i0 as *mut Map)));
    0
}

pub unsafe fn map_get_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::get(
        rt::this(Ptr::new(i0 as *mut Map)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn map_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Map::set(
        rt::this(Ptr::new(i0 as *mut Map)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<MaybeLocal<Map>, 1>(r);
    w_r[0]
}

pub unsafe fn map_has_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::has(
        rt::this(Ptr::new(i0 as *mut Map)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn map_delete_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::delete(
        rt::this(Ptr::new(i0 as *mut Map)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn map_get_for_cxx_value(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::get_value(
        rt::this(Ptr::new(i0 as *mut Map)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
        Ptr::new(i2 as *mut bool),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn map_as_array_for_cxx(i0: usize) -> usize {
    let r = Map::as_array(rt::this(Ptr::new(i0 as *mut Map)));
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn set_make_for_cxx(i0: usize) -> usize {
    let r = Set::make(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<Set>, 1>(r);
    w_r[0]
}

pub unsafe fn set_size_for_cxx(i0: usize) -> usize {
    let r = Set::size(rt::this(Ptr::new(i0 as *mut Set)));
    r as usize
}

pub unsafe fn set_clear_for_cxx(i0: usize) -> usize {
    Set::clear(rt::this(Ptr::new(i0 as *mut Set)));
    0
}

pub unsafe fn set_add_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Set::add(
        rt::this(Ptr::new(i0 as *mut Set)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Set>, 1>(r);
    w_r[0]
}

pub unsafe fn set_has_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Set::has(
        rt::this(Ptr::new(i0 as *mut Set)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn set_delete_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Set::delete(
        rt::this(Ptr::new(i0 as *mut Set)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn set_as_array_for_cxx(i0: usize) -> usize {
    let r = Set::as_array(rt::this(Ptr::new(i0 as *mut Set)));
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_make_for_cxx(i0: usize) -> usize {
    let r = PromiseResolver::make(rt::from_c_words::<Local<Context>, 1>([i0]));
    let w_r = rt::c_words::<MaybeLocal<PromiseResolver>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_get_promise_for_cxx(i0: usize) -> usize {
    let r = PromiseResolver::get_promise(rt::this(Ptr::new(i0 as *mut PromiseResolver)));
    let w_r = rt::c_words::<Local<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_resolve_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = PromiseResolver::resolve(
        rt::this(Ptr::new(i0 as *mut PromiseResolver)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_reject_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = PromiseResolver::reject(
        rt::this(Ptr::new(i0 as *mut PromiseResolver)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_catch_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Promise::catch(
        rt::this(Ptr::new(i0 as *mut Promise)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_then_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Promise::then(
        rt::this(Ptr::new(i0 as *mut Promise)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_then_for_cxx_with_on_rejected(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Promise::then_with_on_rejected(
        rt::this(Ptr::new(i0 as *mut Promise)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
        rt::from_c_words::<Local<Function>, 1>([i3]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_has_handler_for_cxx(i0: usize) -> usize {
    let r = Promise::has_handler(rt::this(Ptr::new(i0 as *mut Promise)));
    r as usize
}

pub unsafe fn promise_result_for_cxx(i0: usize) -> usize {
    let r = Promise::result(rt::this(Ptr::new(i0 as *mut Promise)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_state_for_cxx(i0: usize) -> usize {
    let r = Promise::state(rt::this(Ptr::new(i0 as *mut Promise)));
    let w_r = rt::c_words::<PromiseState, 1>(r);
    w_r[0]
}

pub unsafe fn promise_mark_as_handled_for_cxx(i0: usize) -> usize {
    Promise::mark_as_handled(rt::this(Ptr::new(i0 as *mut Promise)));
    0
}

pub unsafe fn promise_mark_as_silent_for_cxx(i0: usize) -> usize {
    Promise::mark_as_silent(rt::this(Ptr::new(i0 as *mut Promise)));
    0
}

pub unsafe fn proxy_get_target_for_cxx(i0: usize) -> usize {
    let r = Proxy::get_target(rt::this(Ptr::new(i0 as *mut Proxy)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn proxy_get_handler_for_cxx(i0: usize) -> usize {
    let r = Proxy::get_handler(rt::this(Ptr::new(i0 as *mut Proxy)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn proxy_is_revoked_for_cxx(i0: usize) -> usize {
    let r = Proxy::is_revoked(rt::this(Ptr::new(i0 as *mut Proxy)));
    r as usize
}

pub unsafe fn proxy_revoke_for_cxx(i0: usize) -> usize {
    Proxy::revoke(rt::this(Ptr::new(i0 as *mut Proxy)));
    0
}

pub unsafe fn proxy_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Proxy::make(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i1]),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Proxy>, 1>(r);
    w_r[0]
}

pub unsafe fn compiled_wasm_module_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    CompiledWasmModule::construct(
        rt::this(Ptr::new(i0 as *mut CompiledWasmModule)),
        rt::from_c_words::<shared_ptr<NativeModule>, 2>([i1, i2]),
        Ptr::new(i3 as *mut string),
    );
    0
}

impl CompiledWasmModule {
    /// Serialize the compiled module. The serialized data does not include the
    /// wire bytes.
    pub unsafe fn serialize(&self, ret: Ptr<OwnedBuffer>) {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC9081.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(), c"v8.wasm".as_ptr()
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC9081.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"wasm.SerializeModule".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"wasm.SerializeModule".p(),
                h,
            );
        }
        rt::object!(wasm_serializer = WasmSerializer::construct(self.native_module.get()));
        let buffer_size = wasm_serializer.get_serialized_native_module_size();
        rt::object!(mut buffer = UniqueArray::<u8>::new_for_overwrite(buffer_size));
        if !wasm_serializer.serialize_native_module(Vector::from_span(buffer.as_span())) {
            *ret.m() = OwnedBuffer::new();
            return;
        }
        *ret.m() = {
            OwnedBuffer::with_buffer(
                UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::from_u8(Ptr::to(
                    &mut rt::scoped(buffer.release_data()).0,
                )),
                buffer_size,
            )
        };
    }
}

pub unsafe fn compiled_wasm_module_serialize_for_cxx(i0: usize, i1: usize) -> usize {
    CompiledWasmModule::serialize(rt::this(Ptr::new(i1 as *mut CompiledWasmModule)), Ptr::new(i0 as *mut OwnedBuffer));
    i0
}

pub unsafe fn compiled_wasm_module_get_wire_bytes_ref_for_cxx(i0: usize) -> [usize; 2] {
    let r = CompiledWasmModule::get_wire_bytes_ref(rt::this(Ptr::new(i0 as *mut CompiledWasmModule)));
    rt::c_words::<span<u8>, 2>(r)
}

pub unsafe fn wasm_memory_object_buffer_for_cxx(i0: usize) -> usize {
    let r = v8_wasm::WasmMemoryObject::buffer(rt::this(Ptr::new(i0 as *mut v8_wasm::WasmMemoryObject)));
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_memory_object_get_buffer_for_cxx(i0: usize) -> usize {
    let r = v8_wasm::WasmMemoryObject::get_buffer(rt::this(Ptr::new(i0 as *mut v8_wasm::WasmMemoryObject)));
    let w_r = rt::c_words::<Local<ArrayBufferBase>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_module_object_get_compiled_module_for_cxx(i0: usize, i1: usize) -> usize {
    v8_wasm::WasmModuleObject::get_compiled_module(
        rt::this(Ptr::new(i1 as *mut v8_wasm::WasmModuleObject)),
        Ptr::new(i0 as *mut CompiledWasmModule),
    );
    i0
}

pub unsafe fn wasm_module_object_from_compiled_module_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_wasm::WasmModuleObject::from_compiled_module(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        Ptr::new(i1 as *mut CompiledWasmModule),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_module_object_compile_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_wasm::WasmModuleObject::compile(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<span<u8>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_module_object_compile_for_cxx_with_options(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_wasm::WasmModuleObject::compile_with_options(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<span<u8>, 2>([i1, i2]),
        Ptr::new(i3 as *mut WasmModuleObjectCompileOptions),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_memory_map_descriptor_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = WasmMemoryMapDescriptor::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as i32);
    let w_r = rt::c_words::<Local<WasmMemoryMapDescriptor>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_memory_map_descriptor_map_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = WasmMemoryMapDescriptor::map(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i1]),
        rt::from_c_words::<Local<v8_wasm::WasmMemoryObject>, 1>([i2]),
        i3 as usize,
    );
    r as usize
}

pub unsafe fn wasm_memory_map_descriptor_unmap_for_cxx(i0: usize, i1: usize) -> usize {
    let r = WasmMemoryMapDescriptor::unmap(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn allocator_new_default_allocator_for_cxx() -> usize {
    let r = v8_array_buffer::ArrayBufferAllocator::new_default_allocator();
    r.raw() as usize
}

pub unsafe fn array_buffer_base_is_shared_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_shared(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_base_is_detachable_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_detachable(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_base_was_detached_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::was_detached(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_base_is_immutable_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_immutable(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_base_copy_array_buffer_bytes_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = ArrayBufferBase::copy_array_buffer_bytes(
        rt::this(Ptr::new(i0 as *mut ArrayBufferBase)),
        i1 as usize,
        i2 as usize,
        rt::from_c_words::<Local<ArrayBufferBase>, 1>([i3]),
        i4 as usize,
    );
    r as usize
}

pub unsafe fn array_buffer_detach_for_cxx_with_key(i0: usize, i1: usize) -> usize {
    let r = ArrayBuffer::detach_with_key(
        rt::this(Ptr::new(i0 as *mut ArrayBuffer)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_detach_for_cxx(i0: usize) -> usize {
    ArrayBuffer::detach(rt::this(Ptr::new(i0 as *mut ArrayBuffer)));
    0
}

pub unsafe fn array_buffer_set_detach_key_for_cxx(i0: usize, i1: usize) -> usize {
    ArrayBuffer::set_detach_key(rt::this(Ptr::new(i0 as *mut ArrayBuffer)), rt::from_c_words::<Local<Value>, 1>([i1]));
    0
}

pub unsafe fn array_buffer_base_byte_length_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::byte_length(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_base_max_byte_length_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::max_byte_length(rt::this(Ptr::new(i0 as *mut ArrayBufferBase)));
    r as usize
}

pub unsafe fn array_buffer_maybe_new_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBuffer::maybe_new(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<ArrayBuffer>, 1>(r);
    w_r[0]
}

impl ArrayBuffer {
    /// Attempt to create a new ArrayBuffer. Allocate |byte_length| bytes.
    /// Allocated memory will be owned by a created ArrayBuffer and
    /// will be deallocated when it is garbage-collected,
    /// unless the object is externalized. If allocation fails, the Maybe
    /// returned will be empty.
    pub unsafe fn maybe_new(
        isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> MaybeLocal<Self> {
        let i_isolate = isolate.cast::<Isolate>();
        let object = i_isolate.array_buffer_allocator();
        let max: usize =
            ((*object.cast::<Ptr<v8_array_buffer::ArrayBufferAllocatorVtable>>()).max_allocation_size)(object.raw());
        if byte_length > max {
            return MaybeLocal::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result = MaybeDirectHandle::from_maybe_handle(i_isolate.factory().new_js_array_buffer_and_backing_store(
            byte_length,
            get_initialized_flag(initialization_mode),
            AllocationType::Young,
        ));
        let mut array_buffer = <DirectHandle<JSArrayBuffer>>::new();
        if !result.to_handle(array_buffer.p()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_unshared(array_buffer))
    }
}

pub unsafe fn array_buffer_make_for_cxx_usize(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBuffer::make_usize(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBuffer::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<shared_ptr<BackingStore>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_new_backing_store_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ArrayBuffer::new_backing_store(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
        BackingStoreOnFailureMode::from_raw(i3 as i32),
    );
    let w_r = rt::c_words::<unique_ptr<BackingStore, default_delete<BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_group_sandbox_contains_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::IsolateGroup::sandbox_contains(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        Ptr::new(i1 as *mut rt::c_void),
    );
    r as usize
}

pub unsafe fn isolate_group_get_sandbox_address_space_for_cxx(i0: usize) -> usize {
    let r =
        v8_isolate::IsolateGroup::get_sandbox_address_space(rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)));
    r.raw() as usize
}

pub unsafe fn isolate_group_set_in_sandbox_allocator_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::IsolateGroup::set_in_sandbox_allocator(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        rt::from_c_words::<shared_ptr<Allocator>, 2>([i1, i2]),
    );
    0
}

impl ArrayBuffer {
    /// Returns a new standalone BackingStore that takes over the ownership of
    /// the given buffer. The destructor of the BackingStore invokes the given
    /// deleter callback.
    ///
    /// The result can be later passed to ArrayBuffer::New. The raw pointer
    /// to the buffer must not be passed again to any V8 API function.
    pub unsafe fn new_backing_store_void(
        data: Ptr<rt::c_void>,
        byte_length: usize,
        deleter: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: Ptr<rt::c_void>,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        let _cmp = byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH;
        rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        Utils::api_check(data.is_null() || Sandbox::current().contains_void(data), c"v8_ArrayBuffer_NewBackingStore".p(), c"When the V8 Sandbox is enabled, ArrayBuffer backing stores must be allocated inside the sandbox address space. Please use an appropriate ArrayBuffer::Allocator to allocate these buffers, or disable the sandbox.".p());
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::wrap_allocation(data, byte_length, deleter, deleter_data, SharedFlag::new(false))).0)));
        unique_ptr::with_ptr(backing_store.release().cast())
    }
}

pub unsafe fn array_buffer_new_backing_store_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ArrayBuffer::new_backing_store_void(
        Ptr::new(i0 as *mut rt::c_void),
        i1 as usize,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>>(i2),
        Ptr::new(i3 as *mut rt::c_void),
    );
    let w_r = rt::c_words::<unique_ptr<BackingStore, default_delete<BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_new_resizable_backing_store_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ArrayBuffer::new_resizable_backing_store(i0 as usize, i1 as usize);
    let w_r = rt::c_words::<unique_ptr<BackingStore, default_delete<BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_view_buffer_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::buffer(rt::this(Ptr::new(i0 as *mut ArrayBufferView)));
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_view_get_buffer_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::get_buffer(rt::this(Ptr::new(i0 as *mut ArrayBufferView)));
    let w_r = rt::c_words::<Local<ArrayBufferBase>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_view_copy_contents_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBufferView::copy_contents(
        rt::this(Ptr::new(i0 as *mut ArrayBufferView)),
        Ptr::new(i1 as *mut rt::c_void),
        i2 as usize,
    );
    r as usize
}

pub unsafe fn array_buffer_view_get_contents_for_cxx(i0: usize, i1: usize, i2: usize) -> [usize; 2] {
    let r = ArrayBufferView::get_contents(
        rt::this(Ptr::new(i0 as *mut ArrayBufferView)),
        rt::from_c_words::<span<u8>, 2>([i1, i2]),
    );
    rt::c_words::<span<u8>, 2>(r)
}

pub unsafe fn array_buffer_view_has_buffer_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::has_buffer(rt::this(Ptr::new(i0 as *mut ArrayBufferView)));
    r as usize
}

pub unsafe fn array_buffer_view_byte_offset_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::byte_offset(rt::this(Ptr::new(i0 as *mut ArrayBufferView)));
    r as usize
}

pub unsafe fn array_buffer_view_byte_length_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::byte_length(rt::this(Ptr::new(i0 as *mut ArrayBufferView)));
    r as usize
}

pub unsafe fn typed_array_length_for_cxx(i0: usize) -> usize {
    let r = TypedArray::length(rt::this(Ptr::new(i0 as *mut TypedArray)));
    r as usize
}

pub unsafe fn bigint64_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = BigInt64Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<BigInt64Array>, 1>(r);
    w_r[0]
}

pub unsafe fn big_uint64_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = BigUint64Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<BigUint64Array>, 1>(r);
    w_r[0]
}

pub unsafe fn float16_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Float16Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Float16Array>, 1>(r);
    w_r[0]
}

pub unsafe fn float32_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Float32Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Float32Array>, 1>(r);
    w_r[0]
}

pub unsafe fn float64_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Float64Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Float64Array>, 1>(r);
    w_r[0]
}

pub unsafe fn int16_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Int16Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Int16Array>, 1>(r);
    w_r[0]
}

pub unsafe fn int32_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Int32Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Int32Array>, 1>(r);
    w_r[0]
}

pub unsafe fn int8_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Int8Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Int8Array>, 1>(r);
    w_r[0]
}

pub unsafe fn uint16_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Uint16Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Uint16Array>, 1>(r);
    w_r[0]
}

pub unsafe fn uint32_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Uint32Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Uint32Array>, 1>(r);
    w_r[0]
}

pub unsafe fn uint8_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Uint8Array::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Uint8Array>, 1>(r);
    w_r[0]
}

pub unsafe fn uint8_clamped_array_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Uint8ClampedArray::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<Uint8ClampedArray>, 1>(r);
    w_r[0]
}

pub unsafe fn data_view_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = DataView::make(rt::from_c_words::<Local<ArrayBufferBase>, 1>([i0]), i1 as usize, i2 as usize);
    let w_r = rt::c_words::<Local<DataView>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_make_for_cxx_usize(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SharedArrayBuffer::make_usize(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<Local<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_maybe_new_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SharedArrayBuffer::maybe_new(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SharedArrayBuffer::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<shared_ptr<BackingStore>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<Local<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_new_backing_store_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = SharedArrayBuffer::new_backing_store(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
        BackingStoreOnFailureMode::from_raw(i3 as i32),
    );
    let w_r = rt::c_words::<unique_ptr<BackingStore, default_delete<BackingStore>>, 1>(r);
    w_r[0]
}

impl SharedArrayBuffer {
    /// Returns a new standalone BackingStore that takes over the ownership of
    /// the given buffer. The destructor of the BackingStore invokes the given
    /// deleter callback.
    ///
    /// The result can be later passed to SharedArrayBuffer::New. The raw pointer
    /// to the buffer must not be passed again to any V8 functions.
    pub unsafe fn new_backing_store_void(
        data: Ptr<rt::c_void>,
        byte_length: usize,
        deleter: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: Ptr<rt::c_void>,
    ) -> unique_ptr<BackingStore, default_delete<BackingStore>> {
        let _cmp = byte_length <= JSArrayBuffer::MAX_BYTE_LENGTH;
        rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr(Ptr::to(&mut rt::scoped(backing_store::BackingStore::wrap_allocation(data, byte_length, deleter, deleter_data, SharedFlag::new(true))).0)));
        unique_ptr::with_ptr(backing_store.release().cast())
    }
}

pub unsafe fn shared_array_buffer_new_backing_store_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = SharedArrayBuffer::new_backing_store_void(
        Ptr::new(i0 as *mut rt::c_void),
        i1 as usize,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>>(i2),
        Ptr::new(i3 as *mut rt::c_void),
    );
    let w_r = rt::c_words::<unique_ptr<BackingStore, default_delete<BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_for_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::for_(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_for_api_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::for_api(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_async_dispose_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_async_dispose(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_async_iterator_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_async_iterator(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_dispose_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_dispose(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_has_instance_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_has_instance(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_is_concat_spreadable_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_is_concat_spreadable(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_iterator_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_iterator(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_match_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_match(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_replace_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_replace(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_search_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_search(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_split_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_split(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_to_primitive_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_to_primitive(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_to_string_tag_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_to_string_tag(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_unscopables_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_unscopables(Ptr::new(i0 as *mut v8_isolate::Isolate));
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn private_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Private::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Private>, 1>(r);
    w_r[0]
}

pub unsafe fn private_for_api_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Private::for_api(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Private>, 1>(r);
    w_r[0]
}

pub unsafe fn number_new_from_int32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Number::new_from_int32(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as i32);
    let w_r = rt::c_words::<Local<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn number_new_from_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Number::new_from_uint32(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as u32);
    let w_r = rt::c_words::<Local<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn number_make_for_cxx(i0: usize, f0: usize) -> usize {
    let r = v8_primitive::Number::make_f64(Ptr::new(i0 as *mut v8_isolate::Isolate), f64::from_bits(f0 as u64));
    let w_r = rt::c_words::<Local<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn integer_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Integer::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as i32);
    let w_r = rt::c_words::<Local<Integer>, 1>(r);
    w_r[0]
}

pub unsafe fn integer_new_from_unsigned_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Integer::new_from_unsigned(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as u32);
    let w_r = rt::c_words::<Local<Integer>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::make(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as isize);
    let w_r = rt::c_words::<Local<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_new_from_unsigned_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::new_from_unsigned(Ptr::new(i0 as *mut v8_isolate::Isolate), i1 as usize);
    let w_r = rt::c_words::<Local<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_new_from_words_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::BigInt::new_from_words(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as i32,
        i2 as i32,
        Ptr::new(i3 as *mut usize),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_uint64_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::uint64_value(
        rt::this(Ptr::new(i0 as *mut v8_primitive::BigInt)),
        Ptr::new(i1 as *mut bool),
    );
    r as usize
}

pub unsafe fn bigint_int64_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::int64_value(
        rt::this(Ptr::new(i0 as *mut v8_primitive::BigInt)),
        Ptr::new(i1 as *mut bool),
    );
    r as usize
}

pub unsafe fn bigint_word_count_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::BigInt::word_count(rt::this(Ptr::new(i0 as *mut v8_primitive::BigInt)));
    r as usize
}

pub unsafe fn bigint_to_words_array_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_primitive::BigInt::to_words_array(
        rt::this(Ptr::new(i0 as *mut v8_primitive::BigInt)),
        Ptr::new(i1 as *mut i32),
        Ptr::new(i2 as *mut i32),
        Ptr::new(i3 as *mut usize),
    );
    0
}

pub unsafe fn isolate_adjust_amount_of_external_allocated_memory_impl_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::adjust_amount_of_external_allocated_memory_impl(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        i1 as isize,
    );
    r as usize
}

impl v8_isolate::Isolate {
    /// This triggers garbage collections until either `allocate` succeeds, or
    /// until v8 gives up and triggers an OOM error.
    pub unsafe fn retry_custom_allocate(&self, allocate: Ptr<function_11_2<bool>>) -> bool {
        let heap = self.p().cast::<Isolate>().heap_mut();
        heap.allocator().retry_custom_allocate(
            rt::function_ref!(move || allocate.call::<bool>()),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }
}

pub unsafe fn isolate_retry_custom_allocate_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::retry_custom_allocate(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut function_11_2<bool>),
    );
    r as usize
}

pub unsafe fn isolate_group_construct_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::IsolateGroup::construct(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        Ptr::new(i1 as *mut Ptr<IsolateGroup>),
    );
    0
}

pub unsafe fn isolate_group_construct_copy_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::IsolateGroup::construct_copy(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        Ptr::new(i1 as *mut v8_isolate::IsolateGroup),
    );
    0
}

pub unsafe fn isolate_group_assign_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::IsolateGroup::assign(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        Ptr::new(i1 as *mut v8_isolate::IsolateGroup),
    );
    r.raw() as usize
}

pub unsafe fn isolate_group_destroy_for_cxx(i0: usize) -> usize {
    v8_isolate::IsolateGroup::destroy(rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)));
    0
}

pub unsafe fn isolate_group_get_default_for_cxx(i0: usize) -> usize {
    v8_isolate::IsolateGroup::get_default(Ptr::new(i0 as *mut v8_isolate::IsolateGroup));
    i0
}

pub unsafe fn isolate_group_can_create_new_groups_for_cxx() -> usize {
    let r = v8_isolate::IsolateGroup::can_create_new_groups();
    r as usize
}

pub unsafe fn isolate_group_create_for_cxx(i0: usize) -> usize {
    v8_isolate::IsolateGroup::create(Ptr::new(i0 as *mut v8_isolate::IsolateGroup));
    i0
}

pub unsafe fn isolate_group_construct_move_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::IsolateGroup::construct_move(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        Ptr::new(i1 as *mut v8_isolate::IsolateGroup),
    );
    0
}

pub unsafe fn isolate_group_assign_move_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::IsolateGroup::assign_move(
        rt::this(Ptr::new(i0 as *mut v8_isolate::IsolateGroup)),
        Ptr::new(i1 as *mut v8_isolate::IsolateGroup),
    );
    r.raw() as usize
}

pub unsafe fn isolate_get_heap_profiler_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_profiler(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r.raw() as usize
}

pub unsafe fn isolate_set_idle_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_idle(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_get_array_buffer_allocator_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_array_buffer_allocator(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r.raw() as usize
}

pub unsafe fn isolate_in_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::in_context(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_clear_kept_objects_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::clear_kept_objects(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_get_current_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_current_context(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_entered_or_microtask_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_entered_or_microtask_context(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_incumbent_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_incumbent_context(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_current_host_defined_options_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_current_host_defined_options(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    let w_r = rt::c_words::<MaybeLocal<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_throw_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::throw_error_string(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_throw_exception_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::throw_exception(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_has_pending_exception_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::has_pending_exception(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

impl v8_isolate::Isolate {
    /// \copydoc add_gc_prologue_callback(GCCallback, GCType)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn add_gc_prologue_callback_void(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCType,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().add_gc_prologue_callback(callback, gc_type, data);
    }
}

pub unsafe fn isolate_add_gc_prologue_callback_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_isolate::Isolate::add_gc_prologue_callback_void(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        Ptr::new(i2 as *mut rt::c_void),
        i3 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc add_gc_prologue_callback(GCCallback)
    ///
    /// \param data Additional data that was used to install the callback.
    pub unsafe fn remove_gc_prologue_callback_with_data(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().remove_gc_prologue_callback(callback, data);
    }
}

pub unsafe fn isolate_remove_gc_prologue_callback_for_cxx_with_data(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_gc_prologue_callback_with_data(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc add_gc_epilogue_callback(GCCallback, GCType)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn add_gc_epilogue_callback_void(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCType,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().add_gc_epilogue_callback(callback, gc_type, data);
    }
}

pub unsafe fn isolate_add_gc_epilogue_callback_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_isolate::Isolate::add_gc_epilogue_callback_void(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        Ptr::new(i2 as *mut rt::c_void),
        i3 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc remove_gc_epilogue_callback(GCCallback)
    ///
    /// \param data Additional data that was used to install the callback.
    pub unsafe fn remove_gc_epilogue_callback_with_data(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().remove_gc_epilogue_callback(callback, data);
    }
}

pub unsafe fn isolate_remove_gc_epilogue_callback_for_cxx_with_data(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_gc_epilogue_callback_with_data(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

pub unsafe extern "C" fn call_gc_callback_without_data_c(
    p0: *mut v8_isolate::Isolate,
    p1: GCType,
    p2: GCCallbackFlags,
    p3: *mut rt::c_void,
) {
    call_gc_callback_without_data(Ptr::new(p0), p1, p2, Ptr::new(p3))
}

pub unsafe fn call_gc_callback_without_data(
    v8_isolate: Ptr<v8_isolate::Isolate>,
    type_: GCType,
    flags: GCCallbackFlags,
    data: Ptr<rt::c_void>,
) {
    rt::known(
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(
            data.raw() as usize,
        ),
    )(v8_isolate.raw(), type_, flags);
}

impl v8_isolate::Isolate {
    /// Enables the host application to receive a notification before a
    /// garbage collection.
    ///
    /// \param callback The callback to be invoked. The callback is allowed to
    ///    allocate but invocation is not re-entrant: a callback triggering
    ///    garbage collection will not be called again. JS execution is prohibited
    ///    from these callbacks. A single callback may only be registered once.
    /// \param gc_type_filter A filter in case it should be applied.
    pub unsafe fn add_gc_prologue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
        gc_type: GCType,
    ) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.add_gc_prologue_callback_void(Some(call_gc_callback_without_data_c), data, gc_type);
    }
}

pub unsafe fn isolate_add_gc_prologue_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_gc_prologue_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
        i2 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// This function removes a callback which was added by
    /// `add_gc_prologue_callback`.
    ///
    /// \param callback the callback to remove.
    pub unsafe fn remove_gc_prologue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
    ) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.remove_gc_prologue_callback_with_data(Some(call_gc_callback_without_data_c), data);
    }
}

pub unsafe fn isolate_remove_gc_prologue_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_gc_prologue_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to receive a notification after a
    /// garbage collection.
    ///
    /// \copydetails add_gc_prologue_callback(GCCallback, GCType)
    pub unsafe fn add_gc_epilogue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
        gc_type: GCType,
    ) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.add_gc_epilogue_callback_void(Some(call_gc_callback_without_data_c), data, gc_type);
    }
}

pub unsafe fn isolate_add_gc_epilogue_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_gc_epilogue_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
        i2 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// This function removes a callback which was added by
    /// `add_gc_epilogue_callback`.
    ///
    /// \param callback the callback to remove.
    pub unsafe fn remove_gc_epilogue_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
    ) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.remove_gc_epilogue_callback_with_data(Some(call_gc_callback_without_data_c), data);
    }
}

pub unsafe fn isolate_remove_gc_epilogue_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_gc_epilogue_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
    );
    0
}

pub unsafe fn isolate_set_embedder_roots_handler_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_embedder_roots_handler(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut EmbedderRootsHandler),
    );
    0
}

pub unsafe fn isolate_get_cpp_heap_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_cpp_heap(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r.raw() as usize
}

impl v8_isolate::Isolate {
    /// Sets a callback on the isolate that gets called when the CppHeap gets
    /// detached. The callback can then either take ownership of the CppHeap, or
    /// the CppHeap gets deallocated.
    pub unsafe fn set_release_cpp_heap_callback_for_testing(&self, callback: Option<unsafe extern "C" fn(u64)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_release_cpp_heap_callback(callback);
    }
}

pub unsafe fn isolate_set_release_cpp_heap_callback_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_release_cpp_heap_callback_for_testing(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback that tells V8 how much memory is currently allocated
    /// externally of the V8 heap. Ideally this memory is somehow connected to V8
    /// objects and may get freed-up when the corresponding V8 objects get
    /// collected by a V8 garbage collection.
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(
        &self,
        callback: Option<unsafe extern "C" fn() -> usize>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().set_get_externally_allocated_memory_in_bytes_callback(callback);
    }
}

pub unsafe fn isolate_set_get_externally_allocated_memory_in_bytes_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_get_externally_allocated_memory_in_bytes_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn() -> usize>>(i1),
    );
    0
}

pub unsafe fn isolate_terminate_execution_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::terminate_execution(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_is_execution_terminating_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_execution_terminating(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_cancel_terminate_execution_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::cancel_terminate_execution(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

impl v8_isolate::Isolate {
    /// Request V8 to interrupt long running JavaScript code and invoke
    /// the given |callback| passing the given |data| to it. After |callback|
    /// returns control will be returned to the JavaScript code.
    /// There may be a number of interrupt requests in flight.
    /// Can be called from another thread without acquiring a |Locker|.
    /// Registered |callback| must not reenter interrupted Isolate.
    pub unsafe fn request_interrupt(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.request_interrupt(callback, data);
    }
}

pub unsafe fn isolate_request_interrupt_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::request_interrupt(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

pub unsafe fn isolate_has_pending_background_tasks_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::has_pending_background_tasks(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_request_garbage_collection_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::request_garbage_collection_for_testing(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        GarbageCollectionType::from_raw(i1 as u32),
    );
    0
}

pub unsafe fn isolate_request_garbage_collection_for_testing_for_cxx_with_stack_state(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    v8_isolate::Isolate::request_garbage_collection_for_testing_with_stack_state(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        GarbageCollectionType::from_raw(i1 as u32),
        EmbedderStackState::from_raw(i2 as i32),
    );
    0
}

pub unsafe fn isolate_get_current_for_cxx() -> usize {
    let r = v8_isolate::Isolate::get_current();
    r.raw() as usize
}

pub unsafe fn isolate_try_get_current_for_cxx() -> usize {
    let r = v8_isolate::Isolate::try_get_current();
    r.raw() as usize
}

pub unsafe fn isolate_is_current_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_current(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_allocate_for_cxx() -> usize {
    let r = v8_isolate::Isolate::allocate();
    r.raw() as usize
}

pub unsafe fn isolate_allocate_for_cxx_with_group(i0: usize) -> usize {
    let r = v8_isolate::Isolate::allocate_with_group(Ptr::new(i0 as *mut v8_isolate::IsolateGroup));
    r.raw() as usize
}

pub unsafe fn isolate_get_group_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::get_group(
        rt::this(Ptr::new(i1 as *mut v8_isolate::Isolate)),
        Ptr::new(i0 as *mut v8_isolate::IsolateGroup),
    );
    i0
}

pub unsafe fn create_params_construct_for_cxx(i0: usize) -> usize {
    CreateParams::construct(rt::this(Ptr::new(i0 as *mut CreateParams)));
    0
}

pub unsafe fn create_params_destroy_for_cxx(i0: usize) -> usize {
    CreateParams::destroy(rt::this(Ptr::new(i0 as *mut CreateParams)));
    0
}

pub unsafe fn isolate_initialize_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::initialize(Ptr::new(i0 as *mut v8_isolate::Isolate), Ptr::new(i1 as *mut CreateParams));
    0
}

impl v8_isolate::Isolate {
    /// Initialize an Isolate previously allocated by Isolate::Allocate().
    /// This is separate so that tests can provide a different |isolate|.
    pub unsafe fn initialize(v8_isolate: Ptr<Self>, params: Ptr<CreateParams>) {
        let i_isolate = v8_isolate.cast::<Isolate>();
        {
            rt::scoped!(
                shared_ptr<v8_array_buffer::ArrayBufferAllocator>,
                allocator = shared_ptr::new_copy(params.array_buffer_allocator_shared)
            );
            if allocator.to_bool() {
                check!(
                    params.array_buffer_allocator.is_null() || params.array_buffer_allocator == allocator.get(),
                    c"params.array_buffer_allocator == nullptr || params.array_buffer_allocator == allocator.get()"
                );
                i_isolate.set_array_buffer_allocator(allocator.get());
                i_isolate.set_array_buffer_allocator_shared(shared_ptr::new_move(allocator.p()));
            } else {
                check_not_null!(params.array_buffer_allocator, c"(params.array_buffer_allocator) != nullptr");
                i_isolate.set_array_buffer_allocator(params.array_buffer_allocator);
            }
        }
        if !params.snapshot_blob.is_null() {
            i_isolate.set_snapshot_blob(params.snapshot_blob);
        } else {
            i_isolate.set_snapshot_blob(Snapshot::default_snapshot_blob());
        }
        if params.fatal_error_callback.is_some() {
            v8_isolate.set_fatal_error_handler(params.fatal_error_callback);
        }
        if params.oom_error_callback.is_some() {
            v8_isolate.set_oom_error_handler(params.oom_error_callback);
        }
        if params.counter_lookup_callback.is_some() {
            v8_isolate.set_counter_function(params.counter_lookup_callback);
        }
        if params.create_histogram_callback.is_some() {
            v8_isolate.set_create_histogram_function(params.create_histogram_callback);
        }
        if params.add_histogram_sample_callback.is_some() {
            v8_isolate.set_add_histogram_sample_function(params.add_histogram_sample_callback);
        }
        i_isolate.set_api_external_references(params.external_references);
        i_isolate.set_allow_atomics_wait(params.allow_atomics_wait);
        let mut cpp_heap = params.cpp_heap;
        if cpp_heap.is_null() {
            cpp_heap = Ptr::to(
                &mut rt::scoped(CppHeap::create(
                    V8::get_current_platform(),
                    Ptr::to(
                        &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(
                            &mut rt::scoped(VectorCustomSpaceBase::new()).0,
                        )))
                        .0,
                    ),
                ))
                .0,
            )
            .release();
        }
        i_isolate.heap_mut().configure_heap(params.constraints.p(), cpp_heap);
        if !params.constraints.stack_limit().is_null() {
            let limit = params.constraints.stack_limit().raw() as usize;
            i_isolate.stack_guard().set_stack_limit(limit);
            i_isolate.set_stack_size(Stack::get_stack_start().to_usize().wrapping_sub(limit));
        }
        // TODO(v8:2487): Once we got rid of Isolate::Current(), we can remove this.
        let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
        if i_isolate.snapshot_blob().is_null() {
            fatal!(c"V8 snapshot blob was not set during initialization. This can mean that the snapshot blob file is corrupted or missing.");
        }
        if !Snapshot::initialize(i_isolate) {
            // If snapshot data was provided and we failed to deserialize it must
            // have been corrupted.
            fatal!(c"Failed to deserialize the V8 snapshot blob. This can mean that the snapshot blob file is corrupted or missing.");
        }
        // Set up code event handlers. Needs to be after i::Snapshot::Initialize
        // because that is where we add the isolate to WasmEngine.
        let code_event_handler = params.code_event_handler;
        if code_event_handler.is_some() {
            v8_isolate.set_jit_code_event_handler(JitCodeEventOptions::JitCodeEventEnumExisting, code_event_handler);
        }
        if {
            rt::scoped!(shared_ptr<TaskRunner>, t = V8::get_current_platform().get_foreground_task_runner(v8_isolate));
            let object = t.arrow();
            !((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw())
        } {
            fatal!(c"The current platform's foreground task runner does not have non-nestable tasks enabled. The embedder must provide one.");
        }
    }
}

pub unsafe fn isolate_make_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::make(Ptr::new(i0 as *mut CreateParams));
    r.raw() as usize
}

pub unsafe fn isolate_make_for_cxx_isolate_group(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::make_isolate_group(
        Ptr::new(i0 as *mut v8_isolate::IsolateGroup),
        Ptr::new(i1 as *mut CreateParams),
    );
    r.raw() as usize
}

pub unsafe fn isolate_dispose_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::dispose(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_deinitialize_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::deinitialize(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_free_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::free(Ptr::new(i0 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn isolate_dump_and_reset_stats_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::dump_and_reset_stats(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_discard_thread_specific_metadata_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::discard_thread_specific_metadata(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_enter_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::enter(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_exit_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::exit(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_abort_on_uncaught_exception_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_abort_on_uncaught_exception_callback(callback);
    }
}

pub unsafe fn isolate_set_abort_on_uncaught_exception_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_abort_on_uncaught_exception_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming dynamic
    /// import() language feature to load modules.
    pub unsafe fn set_host_import_module_dynamically_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_import_module_dynamically_callback(callback);
    }
}

pub unsafe fn isolate_set_host_import_module_dynamically_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_import_module_dynamically_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming dynamic
    /// import() and import.source() language feature to load modules.
    ///
    /// This API is experimental and is expected to be changed or removed in the
    /// future. The callback is currently only called when for source-phase
    /// imports. Evaluation-phase imports use the existing
    /// host_import_module_dynamically_callback callback.
    pub unsafe fn set_host_import_module_with_phase_dynamically_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64, u64, i32, u64) -> u64>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_import_module_with_phase_dynamically_callback(callback);
    }
}

pub unsafe fn isolate_set_host_import_module_with_phase_dynamically_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_import_module_with_phase_dynamically_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64, u64, i32, u64) -> u64>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming import.meta
    /// language feature to retrieve host-defined meta data for a module.
    pub unsafe fn set_host_initialize_import_meta_object_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_initialize_import_meta_object_callback(callback);
    }
}

pub unsafe fn isolate_set_host_initialize_import_meta_object_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_initialize_import_meta_object_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming ShadowRealm
    /// construction language feature to retrieve host created globals.
    pub unsafe fn set_host_create_shadow_realm_context_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64) -> u64>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_host_create_shadow_realm_context_callback(callback);
    }
}

pub unsafe fn isolate_set_host_create_shadow_realm_context_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_create_shadow_realm_context_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64) -> u64>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called when the stack property of Error
    /// is accessed.
    pub unsafe fn set_prepare_stack_trace_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, u64) -> u64>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_prepare_stack_trace_callback(callback);
    }
}

pub unsafe fn isolate_set_prepare_stack_trace_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_prepare_stack_trace_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, u64) -> u64>>(i1),
    );
    0
}

pub unsafe fn isolate_get_stack_trace_limit_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_stack_trace_limit(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn disallow_javascript_execution_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    DisallowJavascriptExecutionScope::construct(
        rt::this(Ptr::new(i0 as *mut DisallowJavascriptExecutionScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        OnFailure::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn disallow_javascript_execution_scope_destroy_for_cxx(i0: usize) -> usize {
    DisallowJavascriptExecutionScope::destroy(rt::this(Ptr::new(i0 as *mut DisallowJavascriptExecutionScope)));
    0
}

pub unsafe fn allow_javascript_execution_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    AllowJavascriptExecutionScope::construct(
        rt::this(Ptr::new(i0 as *mut AllowJavascriptExecutionScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn allow_javascript_execution_scope_destroy_for_cxx(i0: usize) -> usize {
    AllowJavascriptExecutionScope::destroy(rt::this(Ptr::new(i0 as *mut AllowJavascriptExecutionScope)));
    0
}

pub unsafe fn suppress_microtask_execution_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    SuppressMicrotaskExecutionScope::construct(
        rt::this(Ptr::new(i0 as *mut SuppressMicrotaskExecutionScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut MicrotaskQueue),
    );
    0
}

pub unsafe fn suppress_microtask_execution_scope_destroy_for_cxx(i0: usize) -> usize {
    SuppressMicrotaskExecutionScope::destroy(rt::this(Ptr::new(i0 as *mut SuppressMicrotaskExecutionScope)));
    0
}

pub unsafe fn isolate_get_data_from_snapshot_once_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::get_data_from_snapshot_once(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        i1 as usize,
    );
    r.raw() as usize
}

pub unsafe fn isolate_get_continuation_preserved_embedder_data_v2_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_continuation_preserved_embedder_data_v2(rt::this(Ptr::new(
        i0 as *mut v8_isolate::Isolate,
    )));
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_set_continuation_preserved_embedder_data_v2_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_continuation_preserved_embedder_data_v2(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<Local<Data>, 1>([i1]),
    );
    0
}

pub unsafe fn isolate_get_continuation_preserved_embedder_data_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_continuation_preserved_embedder_data(rt::this(Ptr::new(
        i0 as *mut v8_isolate::Isolate,
    )));
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_set_continuation_preserved_embedder_data_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_continuation_preserved_embedder_data(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<Local<Data>, 1>([i1]),
    );
    0
}

pub unsafe fn isolate_get_heap_statistics_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::get_heap_statistics(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut HeapStatistics),
    );
    0
}

pub unsafe fn isolate_number_of_heap_spaces_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::number_of_heap_spaces(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_get_heap_space_statistics_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_space_statistics(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut HeapSpaceStatistics),
        i2 as usize,
    );
    r as usize
}

pub unsafe fn isolate_number_of_tracked_heap_object_types_for_cxx(i0: usize) -> usize {
    let r =
        v8_isolate::Isolate::number_of_tracked_heap_object_types(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_get_heap_object_statistics_at_last_gc_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_object_statistics_at_last_gc(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut HeapObjectStatistics),
        i2 as usize,
    );
    r as usize
}

pub unsafe fn isolate_get_heap_code_and_metadata_statistics_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_code_and_metadata_statistics(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut HeapCodeStatistics),
    );
    r as usize
}

pub unsafe fn isolate_measure_memory_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::measure_memory(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>, 1>([i1]),
        MeasureMemoryExecution::from_raw(i2 as i32),
    );
    r as usize
}

pub unsafe fn measure_memory_delegate_default_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = MeasureMemoryDelegate::default(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<PromiseResolver>, 1>([i2]),
        MeasureMemoryMode::from_raw(i3 as i32),
    );
    let w_r = rt::c_words::<unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_stack_sample_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    v8_isolate::Isolate::get_stack_sample(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut RegisterState),
        Ptr::new(i2 as *mut Ptr<rt::c_void>),
        i3 as usize,
        Ptr::new(i4 as *mut SampleInfo),
    );
    0
}

pub unsafe fn isolate_adjust_amount_of_external_allocated_memory_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::adjust_amount_of_external_allocated_memory(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        i1 as isize,
    );
    r as usize
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke for logging event.
    pub unsafe fn set_event_logger(&self, that: Option<unsafe extern "C" fn(*const i8, i32)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_event_logger(that);
    }
}

pub unsafe fn isolate_set_event_logger_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_event_logger(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Adds a callback to notify the host application right before a script
    /// is about to run. If a script re-enters the runtime during executing, the
    /// BeforeCallEnteredCallback is invoked for each re-entrance.
    /// Executing scripts inside the callback will re-trigger the callback.
    pub unsafe fn add_before_call_entered_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.add_before_call_entered_callback(callback);
    }
}

pub unsafe fn isolate_add_before_call_entered_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::add_before_call_entered_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Removes callback that was installed by add_before_call_entered_callback.
    pub unsafe fn remove_before_call_entered_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.remove_before_call_entered_callback(callback);
    }
}

pub unsafe fn isolate_remove_before_call_entered_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_before_call_entered_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Adds a callback to notify the host application when a script finished
    /// running.  If a script re-enters the runtime during executing, the
    /// CallCompletedCallback is only invoked when the outer-most script
    /// execution ends.  Executing scripts inside the callback do not trigger
    /// further callbacks.
    pub unsafe fn add_call_completed_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.add_call_completed_callback(callback);
    }
}

pub unsafe fn isolate_add_call_completed_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::add_call_completed_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Removes callback that was installed by add_call_completed_callback.
    pub unsafe fn remove_call_completed_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.remove_call_completed_callback(callback);
    }
}

pub unsafe fn isolate_remove_call_completed_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_call_completed_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the PromiseHook callback for various promise lifecycle
    /// events.
    pub unsafe fn set_promise_hook(&self, hook: Option<unsafe extern "C" fn(i32, u64, u64)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_promise_hook(hook);
    }
}

pub unsafe fn isolate_set_promise_hook_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_promise_hook(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(i32, u64, u64)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set callback to notify about promise reject with no handler, or
    /// revocation of such a previous notification once the handler is added.
    pub unsafe fn set_promise_reject_callback(&self, callback: Option<unsafe extern "C" fn(rt::InMemory<[u64; 3]>)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_promise_reject_callback(callback);
    }
}

pub unsafe fn isolate_set_promise_reject_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_promise_reject_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(rt::InMemory<[u64; 3]>)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This is a part of experimental Api and might be changed without further
    /// notice.
    /// Do not use it.
    ///
    /// Set callback to notify about a new exception being thrown.
    pub unsafe fn set_exception_propagation_callback(
        &self,
        callback: Option<unsafe extern "C" fn(rt::InMemory<[u64; 5]>)>,
    ) {
        if callback.is_none() {
            return;
        }
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_exception_propagation_callback(callback);
    }
}

pub unsafe fn isolate_set_exception_propagation_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_exception_propagation_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(rt::InMemory<[u64; 5]>)>>(i1),
    );
    0
}

pub unsafe fn isolate_perform_microtask_checkpoint_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::perform_microtask_checkpoint(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

impl v8_isolate::Isolate {
    /// Enqueues the callback to the default MicrotaskQueue
    pub unsafe fn enqueue_microtask(&self, v8_function: Local<Function>) {
        let i_isolate = self.p().cast::<Isolate>();
        let function = Utils::open_direct_handle_function(v8_function.deref());
        let mut handler_context = <DirectHandle<NativeContext>>::new();
        if !JSReceiver::get_context_for_microtask(function).to_handle_direct_handle(handler_context.p()) {
            handler_context = <DirectHandle<NativeContext>>::from_handle(i_isolate.native_context());
        }
        let microtask_queue = handler_context.microtask_queue().cast::<MicrotaskQueue>();
        if !microtask_queue.is_null() {
            ((*microtask_queue.cast::<Ptr<MicrotaskQueueVtable>>()).enqueue_microtask)(
                microtask_queue.raw(),
                self.p().raw(),
                rt::same_bytes(v8_function),
            );
        }
    }
}

pub unsafe fn isolate_enqueue_microtask_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::enqueue_microtask(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<Local<Function>, 1>([i1]),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enqueues the callback to the default MicrotaskQueue.
    pub unsafe fn enqueue_microtask_fn(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().enqueue_microtask_isolate_fn(self.p(), callback, data);
    }
}

pub unsafe fn isolate_enqueue_microtask_for_cxx_fn(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::enqueue_microtask_fn(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

pub unsafe fn isolate_set_microtasks_policy_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_microtasks_policy(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        MicrotasksPolicy::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_get_microtasks_policy_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_microtasks_policy(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    let w_r = rt::c_words::<MicrotasksPolicy, 1>(r);
    w_r[0]
}

impl v8_isolate::Isolate {
    /// Adds a callback to notify the host application after
    /// microtasks were run on the default MicrotaskQueue. The callback is
    /// triggered by explicit run_microtasks call or automatic microtasks execution
    /// (see SetMicrotaskPolicy).
    ///
    /// Callback will trigger even if microtasks were attempted to run,
    /// but the microtasks queue was empty and no single microtask was actually
    /// executed.
    ///
    /// Executing scripts inside the callback will not re-trigger microtasks and
    /// the callback.
    pub unsafe fn add_microtasks_completed_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().add_microtasks_completed_callback(callback, data);
    }
}

pub unsafe fn isolate_add_microtasks_completed_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_microtasks_completed_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl v8_isolate::Isolate {
    /// Removes callback that was installed by add_microtasks_completed_callback.
    pub unsafe fn remove_microtasks_completed_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.default_microtask_queue().remove_microtasks_completed_callback(callback, data);
    }
}

pub unsafe fn isolate_remove_microtasks_completed_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_microtasks_completed_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl v8_isolate::Isolate {
    /// Sets a callback for counting the number of times a feature of V8 is used.
    pub unsafe fn set_use_counter_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self, u32)>) {
        self.p().cast::<Isolate>().set_use_counter_callback(callback);
    }
}

pub unsafe fn isolate_set_use_counter_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_use_counter_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for recording
    /// statistics counters.
    pub unsafe fn set_counter_function(&self, callback: Option<unsafe extern "C" fn(*const i8) -> *mut i32>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.counters().reset_counter_function(callback);
    }
}

pub unsafe fn isolate_set_counter_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_counter_function(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8) -> *mut i32>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for recording
    /// histograms. The create_histogram function returns a
    /// histogram which will later be passed to the add_histogram_sample
    /// function.
    pub unsafe fn set_create_histogram_function(
        &self,
        callback: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.counters().reset_create_histogram_function(callback);
    }
}

pub unsafe fn isolate_set_create_histogram_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_create_histogram_function(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_add_histogram_sample_function(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>,
    ) {
        self.p().cast::<Isolate>().counters().set_add_histogram_sample_function(callback);
    }
}

pub unsafe fn isolate_set_add_histogram_sample_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_add_histogram_sample_function(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, i32)>>(i1),
    );
    0
}

pub unsafe fn isolate_set_metrics_recorder_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_metrics_recorder(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut shared_ptr<Recorder>),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for recording a
    /// predefined set of data as crash keys to be used in postmortem debugging in
    /// case of a crash.
    pub unsafe fn set_add_crash_key_callback(&self, p1: Option<unsafe extern "C" fn(i32, *const string)>) {
        // Deprecated no-op.
    }
}

pub unsafe fn isolate_set_add_crash_key_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_add_crash_key_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(i32, *const string)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for allocating a new
    /// crash key and setting/updating values for them.
    pub unsafe fn set_crash_key_string_callbacks(&self, alloc_: Ptr<function_15_2>, set: Ptr<function_14_2>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_crash_key_string_callbacks(
            Ptr::to(&mut rt::scoped(function_15_2::new_copy(alloc_)).0),
            Ptr::to(&mut rt::scoped(function_14_2::new_copy(set)).0),
        );
    }
}

pub unsafe fn isolate_set_crash_key_string_callbacks_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::set_crash_key_string_callbacks(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut function_15_2),
        Ptr::new(i2 as *mut function_14_2),
    );
    0
}

impl v8_isolate::Isolate {
    /// Optional notification that the system is running low on memory.
    /// V8 uses these notifications to attempt to free memory.
    pub unsafe fn low_memory_notification(&self) {
        let i_isolate = self.p().cast::<Isolate>();
        rt::object!(
            idle_notification_scope =
                NestedTimedHistogramScope::construct(i_isolate.counters().gc_low_memory_notification(), Ptr::null())
        );
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC10926.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(), c"v8".as_ptr()
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC10926.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.GCLowMemoryNotification".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.GCLowMemoryNotification".p(),
                h,
            );
        }
        i_isolate.heap_mut().collect_all_available_garbage(GarbageCollectionReason::LowMemoryNotification);
    }
}

pub unsafe fn isolate_low_memory_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::low_memory_notification(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_context_disposed_notification_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::context_disposed_notification(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        i1 as u8 != 0,
    );
    r as usize
}

pub unsafe fn isolate_context_disposed_notification_for_cxx_context_dependants(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::context_disposed_notification_context_dependants(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        ContextDependants::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_isolate_in_foreground_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::isolate_in_foreground_notification(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_isolate_in_background_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::isolate_in_background_notification(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_set_priority_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_priority(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        IsolatePriority::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_memory_pressure_notification_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::memory_pressure_notification(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        MemoryPressureLevel::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_set_battery_saver_mode_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_battery_saver_mode(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_set_memory_saver_mode_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_memory_saver_mode(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_clear_caches_for_testing_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::clear_caches_for_testing(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_set_is_loading_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_is_loading(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_set_is_input_handling_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_is_input_handling(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_freeze_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::freeze(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_increase_heap_limit_for_debugging_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::increase_heap_limit_for_debugging(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_restore_original_heap_limit_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::restore_original_heap_limit(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_is_heap_limit_increased_for_debugging_for_cxx(i0: usize) -> usize {
    let r =
        v8_isolate::Isolate::is_heap_limit_increased_for_debugging(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

impl v8_isolate::Isolate {
    /// Allows the host application to provide the address of a function that is
    /// notified each time code is added, moved or removed.
    ///
    /// \param options options for the JIT code event handler.
    /// \param event_handler the JIT code event handler, which will be invoked
    ///    each time code is added, moved or removed.
    /// \note \p event_handler won't get notified of existent code.
    /// \note since code removal notifications are not currently issued, the
    ///    \p event_handler may get notifications of code that overlaps earlier
    ///    code notifications. This happens when code areas are reused, and the
    ///    earlier overlapping code areas should therefore be discarded.
    /// \note the events passed to \p event_handler and the strings they point to
    ///    are not guaranteed to live past each call. The \p event_handler must
    ///    copy strings and other parameters it needs to keep around.
    /// \note the set of events declared in JitCodeEvent::EventType is expected to
    ///    grow over time, and the JitCodeEvent structure is expected to accrue
    ///    new members. The \p event_handler function must ignore event codes
    ///    it does not recognize to maintain future compatibility.
    /// \note Use Isolate::CreateParams to get events for code executed during
    ///    Isolate setup.
    pub unsafe fn set_jit_code_event_handler(
        &self,
        options: JitCodeEventOptions,
        event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        // Ensure that logging is initialized for our isolate.
        i_isolate.initialize_logging_and_counters();
        i_isolate.v8_file_logger().set_code_event_handler(options as u32, event_handler);
    }
}

pub unsafe fn isolate_set_jit_code_event_handler_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::set_jit_code_event_handler(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        JitCodeEventOptions::from_raw(i1 as u32),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const JitCodeEvent)>>(i2),
    );
    0
}

pub unsafe fn isolate_set_stack_limit_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_stack_limit(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as usize);
    0
}

pub unsafe fn isolate_get_code_range_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::get_code_range(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut Ptr<rt::c_void>),
        Ptr::new(i2 as *mut usize),
    );
    0
}

pub unsafe fn isolate_get_embedded_code_range_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::get_embedded_code_range(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        Ptr::new(i1 as *mut Ptr<rt::c_void>),
        Ptr::new(i2 as *mut usize),
    );
    0
}

pub unsafe fn isolate_get_js_entry_stubs_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<JSEntryStubs, 48>(
        i0 as *mut JSEntryStubs,
        v8_isolate::Isolate::get_js_entry_stubs(rt::this(Ptr::new(i1 as *mut v8_isolate::Isolate))),
    );
    i0
}

pub unsafe fn isolate_copy_code_pages_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::copy_code_pages(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        i1 as usize,
        Ptr::new(i2 as *mut MemoryRange),
    );
    r as usize
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke in case of fatal errors.
    pub unsafe fn set_fatal_error_handler(&self, callback: Option<unsafe extern "C" fn(*const i8, *const i8)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_exception_behavior(callback);
    }
}

pub unsafe fn isolate_set_fatal_error_handler_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_fatal_error_handler(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, *const i8)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke to check if code generation from
    /// strings should be allowed.
    pub unsafe fn set_modify_code_generation_from_strings_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64, bool) -> rt::Words<u64, u64>>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_modify_code_gen_callback(callback);
    }
}

pub unsafe fn isolate_set_modify_code_generation_from_strings_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_modify_code_generation_from_strings_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64, bool) -> rt::Words<u64, u64>>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke when a dynamic script (e.g. eval or Function) is
    /// compiled from the embedder without a calling user JavaScript script on the
    /// stack.
    pub unsafe fn set_dynamic_script_compiled_from_embedder_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, i32)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_dynamic_script_callback(callback);
    }
}

pub unsafe fn isolate_set_dynamic_script_compiled_from_embedder_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_dynamic_script_compiled_from_embedder_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke to check if wasm code generation should
    /// be allowed.
    pub unsafe fn set_allow_wasm_code_generation_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_allow_wasm_code_gen_callback(callback);
    }
}

pub unsafe fn isolate_set_allow_wasm_code_generation_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_allow_wasm_code_generation_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Embedder over{ride|load} injection points for wasm APIs. The expectation
    /// is that the embedder sets them at most once.
    pub unsafe fn set_wasm_module_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self, u64) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_module_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_module_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_module_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_module_callback_2(
        &self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_deprecated_wasm_module_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_module_callback_for_cxx_2(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_module_callback_2(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_instance_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self, u64) -> bool>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_instance_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_instance_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_instance_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_instance_callback_2(
        &self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_deprecated_wasm_instance_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_instance_callback_for_cxx_2(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_instance_callback_2(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_streaming_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_streaming_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_streaming_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_streaming_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, u64, u64, u64, i32)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_async_resolve_promise_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_async_resolve_promise_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_async_resolve_promise_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64, u64, u64, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_load_source_map_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, *const i8) -> u64>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_load_source_map_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_load_source_map_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_load_source_map_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> u64>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_wasm_custom_descriptors_enabled_callback(callback);
    }
}

pub unsafe fn isolate_set_wasm_custom_descriptors_enabled_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_custom_descriptors_enabled_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_shared_array_buffer_constructor_enabled_callback(
        &self,
        callback: Option<unsafe extern "C" fn(u64) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_sharedarraybuffer_constructor_enabled_callback(callback);
    }
}

pub unsafe fn isolate_set_shared_array_buffer_constructor_enabled_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_shared_array_buffer_constructor_enabled_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback that checks whether a Error.isError should return true for
    /// a JSApiWrapper object, i.e. whether it represents a native JS error. For
    /// example, in an HTML embedder, DOMExceptions are considered native errors.
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Self, u64) -> bool>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_is_js_api_wrapper_native_error_callback(callback);
    }
}

pub unsafe fn isolate_set_is_js_api_wrapper_native_error_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_is_js_api_wrapper_native_error_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback invoked when an ArrayBuffer wrapping an embedder object
    /// is detached.
    pub unsafe fn set_array_buffer_detach_callback(&self, callback: Option<unsafe extern "C" fn(*mut Self, u64)>) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_array_buffer_detach_callback(callback);
    }
}

pub unsafe fn isolate_set_array_buffer_detach_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_array_buffer_detach_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u64)>>(i1),
    );
    0
}

pub unsafe fn isolate_install_conditional_features_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::install_conditional_features(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke in case of OOM errors.
    pub unsafe fn set_oom_error_handler(&self, callback: Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>) {
        let data = Ptr::new(rt::fn_address(callback) as *mut rt::c_void);
        self.set_oom_error_handler_with_data(SetOOMErrorHandlerClosure { _empty: 0 }.to_fn(), data);
    }
}

pub unsafe fn isolate_set_oom_error_handler_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_oom_error_handler(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>>(i1),
    );
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOOMErrorHandlerClosure {
    pub _empty: u8,
}

impl SetOOMErrorHandlerClosure {
    #[inline]
    pub unsafe fn __invoke(location: Ptr<i8>, details: Ptr<OOMDetails>, data: Ptr<rt::c_void>) {
        rt::zeroed!(Self).call(location, details, data);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *const i8, p1: *const OOMDetails, p2: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, location: Ptr<i8>, details: Ptr<OOMDetails>, data: Ptr<rt::c_void>) {
        rt::known(rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>>(
            data.raw() as usize
        ))(location.raw(), details.raw());
    }
}

impl v8_isolate::Isolate {
    /// \copydoc set_oom_error_handler(OOMErrorCallback)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn set_oom_error_handler_with_data(
        &self,
        callback: Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_oom_behavior(callback);
        i_isolate.set_oom_callback_data(data);
    }
}

pub unsafe fn isolate_set_oom_error_handler_for_cxx_with_data(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::set_oom_error_handler_with_data(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>>(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl v8_isolate::Isolate {
    /// Add a callback to invoke in case the heap size is close to the heap limit.
    /// If multiple callbacks are added, only the most recently added callback is
    /// invoked.
    pub unsafe fn add_near_heap_limit_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        data: Ptr<rt::c_void>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().add_near_heap_limit_callback(callback, data);
    }
}

pub unsafe fn isolate_add_near_heap_limit_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_near_heap_limit_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl v8_isolate::Isolate {
    /// Remove the given callback and restore the heap limit to the
    /// given limit. If the given limit is zero, then it is ignored.
    /// If the current heap size is greater than the given limit,
    /// then the heap limit is restored to the minimal limit that
    /// is possible for the current heap size.
    pub unsafe fn remove_near_heap_limit_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.heap_mut().remove_near_heap_limit_callback(callback, heap_limit);
    }
}

pub unsafe fn isolate_remove_near_heap_limit_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_near_heap_limit_callback(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>(i1),
        i2 as usize,
    );
    0
}

pub unsafe fn isolate_automatically_restore_initial_heap_limit_for_cxx(i0: usize, f0: usize) -> usize {
    v8_isolate::Isolate::automatically_restore_initial_heap_limit(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        f64::from_bits(f0 as u64),
    );
    0
}

pub unsafe fn isolate_is_dead_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_dead(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

impl v8_isolate::Isolate {
    /// Adds a message listener (errors only).
    ///
    /// The same message listener can be added more than once and in that
    /// case it will be called more than once for each message.
    ///
    /// If data is specified, it will be passed to the callback when it is called.
    /// Otherwise, the exception object will be passed to the callback instead.
    pub unsafe fn add_message_listener(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64)>,
        data: Local<Value>,
    ) -> bool {
        self.add_message_listener_with_error_level(callback, Self::MESSAGE_ERROR as i32, data)
    }
}

pub unsafe fn isolate_add_message_listener_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::add_message_listener(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64)>>(i1),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    r as usize
}

impl v8_isolate::Isolate {
    /// Adds a message listener.
    ///
    /// The same message listener can be added more than once and in that
    /// case it will be called more than once for each message.
    ///
    /// If data is specified, it will be passed to the callback when it is called.
    /// Otherwise, the exception object will be passed to the callback instead.
    ///
    /// A listener can listen for particular error levels by providing a mask.
    pub unsafe fn add_message_listener_with_error_level(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u64)>,
        message_levels: i32,
        data: Local<Value>,
    ) -> bool {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut list = <DirectHandle<ArrayList>>::from_handle(i_isolate.factory().message_listeners());
        let listener = <DirectHandle<FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
            3,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let callback_obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union(
            from_c_data_message_listener_tag(i_isolate, callback),
        );
        listener.set_value(0, callback_obj.deref_object(), DEFAULT_MODE);
        listener.set_value(
            1,
            if data.base.is_empty() {
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base)
            } else {
                Utils::open_direct_handle_data(data.deref().cast()).deref_object()
            },
            DEFAULT_MODE,
        );
        listener.set(2, Smi::from_int(message_levels));
        list = ArrayList::add_object(
            i_isolate,
            list,
            DirectHandle::from_direct_handle_fixed_array(listener),
            AllocationType::Young,
        );
        i_isolate.heap_mut().set_message_listeners_2(list.deref());
        true
    }
}

pub unsafe fn isolate_add_message_listener_with_error_level_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_isolate::Isolate::add_message_listener_with_error_level(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64)>>(i1),
        i2 as i32,
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    r as usize
}

impl v8_isolate::Isolate {
    /// Remove all message listeners from the specified callback function.
    pub unsafe fn remove_message_listeners(&self, callback: Option<unsafe extern "C" fn(u64, u64)>) {
        let i_isolate = self.p().cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let listeners = i_isolate.heap_mut().message_listeners();
        let roots = ReadOnlyRoots::from_isolate(i_isolate);
        let mut i: i32 = 0;
        while i < listeners.length() {
            'next: {
                if is_undefined_object(listeners.get(i as u32)) {
                    // skip deleted ones
                    break 'next;
                }
                let listener = cast::<FixedArray, Object, _, Tagged<FixedArray>>(listeners.get(i as u32));
                let cur_callback = to_c_data_message_listener_tag(i_isolate, listener.get(0));
                if rt::fn_address(cur_callback) == rt::fn_address(callback) {
                    listeners.set_value(
                        i as u32,
                        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                        DEFAULT_MODE,
                    );
                }
            }
            i += 1;
        }
    }
}

pub unsafe fn isolate_remove_message_listeners_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_message_listeners(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u64)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Callback function for reporting failed access checks.
    pub unsafe fn set_failed_access_check_callback_function(
        &self,
        callback: Option<unsafe extern "C" fn(u64, u32, u64)>,
    ) {
        let i_isolate = self.p().cast::<Isolate>();
        i_isolate.set_failed_access_check_callback(callback);
    }
}

pub unsafe fn isolate_set_failed_access_check_callback_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_failed_access_check_callback_function(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u64, u32, u64)>>(i1),
    );
    0
}

pub unsafe fn isolate_set_capture_stack_trace_for_uncaught_exceptions_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_isolate::Isolate::set_capture_stack_trace_for_uncaught_exceptions(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        i1 as u8 != 0,
        i2 as i32,
        i3 as StackTraceOptions,
    );
    0
}

pub unsafe fn isolate_is_in_use_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_in_use(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn isolate_set_allow_atomics_wait_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_allow_atomics_wait(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)), i1 as u8 != 0);
    0
}

pub unsafe fn isolate_date_time_configuration_change_notification_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::date_time_configuration_change_notification(
        rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)),
        IsolateTimeZoneDetection::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_locale_configuration_change_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::locale_configuration_change_notification(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    0
}

pub unsafe fn isolate_get_default_locale_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::get_default_locale(
        rt::this(Ptr::new(i1 as *mut v8_isolate::Isolate)),
        Ptr::new(i0 as *mut string),
    );
    i0
}

pub unsafe fn isolate_validate_and_canonicalize_unicode_locale_id_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_isolate::Isolate::validate_and_canonicalize_unicode_locale_id(
        rt::this(Ptr::new(i1 as *mut v8_isolate::Isolate)),
        Ptr::new(i0 as *mut Maybe<string>),
        rt::from_c_words::<string_view, 2>([i2, i3]),
    );
    i0
}

pub unsafe fn isolate_get_hash_seed_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_hash_seed(rt::this(Ptr::new(i0 as *mut v8_isolate::Isolate)));
    r as usize
}

pub unsafe fn object_is_code_like_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::is_code_like(
        rt::this(Ptr::new(i0 as *mut v8_object::Object)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    r as usize
}

pub unsafe fn microtask_queue_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = MicrotaskQueue::make(Ptr::new(i0 as *mut v8_isolate::Isolate), MicrotasksPolicy::from_raw(i1 as i32));
    r.raw() as usize
}

pub unsafe fn microtasks_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    MicrotasksScope::construct(
        rt::this(Ptr::new(i0 as *mut MicrotasksScope)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        MicrotasksScopeType::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn microtasks_scope_construct_for_cxx_with_v8_isolate(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    MicrotasksScope::construct_with_v8_isolate(
        rt::this(Ptr::new(i0 as *mut MicrotasksScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        Ptr::new(i2 as *mut MicrotaskQueue),
        MicrotasksScopeType::from_raw(i3 as u32),
    );
    0
}

pub unsafe fn microtasks_scope_destroy_for_cxx(i0: usize) -> usize {
    MicrotasksScope::destroy(rt::this(Ptr::new(i0 as *mut MicrotasksScope)));
    0
}

pub unsafe fn microtasks_scope_perform_checkpoint_for_cxx(i0: usize) -> usize {
    MicrotasksScope::perform_checkpoint(Ptr::new(i0 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn microtasks_scope_get_current_depth_for_cxx(i0: usize) -> usize {
    let r = MicrotasksScope::get_current_depth(Ptr::new(i0 as *mut v8_isolate::Isolate));
    r as usize
}

pub unsafe fn microtasks_scope_is_running_microtasks_for_cxx(i0: usize) -> usize {
    let r = MicrotasksScope::is_running_microtasks(Ptr::new(i0 as *mut v8_isolate::Isolate));
    r as usize
}

pub unsafe fn utf8_value_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Utf8Value::construct(
        rt::this(Ptr::new(i0 as *mut Utf8Value)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn utf8_value_destroy_for_cxx(i0: usize) -> usize {
    Utf8Value::destroy(rt::this(Ptr::new(i0 as *mut Utf8Value)));
    0
}

pub unsafe fn value_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    StringValue::construct(
        rt::this(Ptr::new(i0 as *mut StringValue)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn value_destroy_for_cxx(i0: usize) -> usize {
    StringValue::destroy(rt::this(Ptr::new(i0 as *mut StringValue)));
    0
}

pub unsafe fn value_view_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ValueView::construct(
        rt::this(Ptr::new(i0 as *mut ValueView)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    0
}

pub unsafe fn value_view_destroy_for_cxx(i0: usize) -> usize {
    ValueView::destroy(rt::this(Ptr::new(i0 as *mut ValueView)));
    0
}

pub unsafe fn value_view_check_one_byte_for_cxx(i0: usize, i1: usize) -> usize {
    ValueView::check_one_byte(rt::this(Ptr::new(i0 as *mut ValueView)), i1 as u8 != 0);
    0
}

pub unsafe fn exception_range_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::range_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_reference_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::reference_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_syntax_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::syntax_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_type_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::type_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_wasm_compile_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::wasm_compile_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_wasm_link_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::wasm_link_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_wasm_runtime_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::wasm_runtime_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_wasm_suspend_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::wasm_suspend_error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::error(
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i0]),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_create_message_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        Exception::create_message(Ptr::new(i0 as *mut v8_isolate::Isolate), rt::from_c_words::<Local<Value>, 1>([i1]));
    let w_r = rt::c_words::<Local<Message>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_get_stack_trace_for_cxx(i0: usize) -> usize {
    let r = Exception::get_stack_trace(rt::from_c_words::<Local<Value>, 1>([i0]));
    let w_r = rt::c_words::<Local<StackTrace>, 1>(r);
    w_r[0]
}

pub unsafe fn exception_capture_stack_trace_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Exception::capture_stack_trace(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i1]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_preview_entries_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_object::Object::preview_entries(rt::this(Ptr::new(i0 as *mut v8_object::Object)), Ptr::new(i1 as *mut bool));
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_function_name_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_function_name(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_function_name_str_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_function_name_str(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r.raw() as usize
}

pub unsafe fn cpu_profile_node_get_script_id_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_script_id(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_script_resource_name_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_script_resource_name(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_script_resource_name_str_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_script_resource_name_str(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r.raw() as usize
}

pub unsafe fn cpu_profile_node_is_script_shared_cross_origin_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::is_script_shared_cross_origin(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_line_number_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_line_number(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_column_number_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_column_number(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_hit_line_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_hit_line_count(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_line_ticks_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = CpuProfileNode::get_line_ticks(
        rt::this(Ptr::new(i0 as *mut CpuProfileNode)),
        Ptr::new(i1 as *mut LineTick),
        i2 as u32,
    );
    r as usize
}

pub unsafe fn cpu_profile_node_get_bailout_reason_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_bailout_reason(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r.raw() as usize
}

pub unsafe fn cpu_profile_node_get_hit_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_hit_count(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_node_id_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_node_id(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_source_type_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_source_type(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    let w_r = rt::c_words::<CpuProfileNodeSourceType, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_children_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_children_count(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r as usize
}

pub unsafe fn cpu_profile_node_get_child_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfileNode::get_child(rt::this(Ptr::new(i0 as *mut CpuProfileNode)), i1 as i32);
    r.raw() as usize
}

pub unsafe fn cpu_profile_node_get_parent_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_parent(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r.raw() as usize
}

pub unsafe fn cpu_profile_node_get_deopt_infos_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_deopt_infos(rt::this(Ptr::new(i0 as *mut CpuProfileNode)));
    r.raw() as usize
}

pub unsafe fn cpu_profile_delete_for_cxx(i0: usize) -> usize {
    CpuProfile::delete(rt::this(Ptr::new(i0 as *mut CpuProfile)));
    0
}

pub unsafe fn cpu_profile_get_title_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_title(rt::this(Ptr::new(i0 as *mut CpuProfile)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_get_top_down_root_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_top_down_root(rt::this(Ptr::new(i0 as *mut CpuProfile)));
    r.raw() as usize
}

pub unsafe fn cpu_profile_get_sample_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample(rt::this(Ptr::new(i0 as *mut CpuProfile)), i1 as i32);
    r.raw() as usize
}

pub unsafe fn cpu_profile_get_sample_timestamp_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_timestamp(rt::this(Ptr::new(i0 as *mut CpuProfile)), i1 as i32);
    r as usize
}

pub unsafe fn cpu_profile_get_sample_state_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_state(rt::this(Ptr::new(i0 as *mut CpuProfile)), i1 as i32);
    let w_r = rt::c_words::<StateTag, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_get_sample_embedder_state_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_embedder_state(rt::this(Ptr::new(i0 as *mut CpuProfile)), i1 as i32);
    r as usize
}

pub unsafe fn cpu_profile_get_sample_context_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_context(rt::this(Ptr::new(i0 as *mut CpuProfile)), i1 as i32);
    r.raw() as usize
}

pub unsafe fn cpu_profile_get_start_time_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_start_time(rt::this(Ptr::new(i0 as *mut CpuProfile)));
    r as usize
}

pub unsafe fn cpu_profile_get_end_time_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_end_time(rt::this(Ptr::new(i0 as *mut CpuProfile)));
    r as usize
}

impl CpuProfile {
    /// Prepare a serialized representation of the profile. The result
    /// is written into the stream provided in chunks of specified size.
    ///
    /// For the JSON format, heap contents are represented as an object
    /// with the following structure:
    ///
    /// {
    ///   nodes: [nodes array],
    ///   startTime: number,
    ///   endTime: number
    ///   samples: [strings array]
    ///   timeDeltas: [numbers array]
    /// }
    pub unsafe fn serialize(&self, stream: Ptr<OutputStream>, format: CpuProfileSerializationFormat) {
        Utils::api_check(
            matches!(format, CpuProfileSerializationFormat::JSON),
            c"v8::CpuProfile::Serialize".p(),
            c"Unknown serialization format".p(),
        );
        Utils::api_check(
            ((*stream.cast::<Ptr<OutputStreamVtable>>()).get_chunk_size)(stream.raw()) > 0,
            c"v8::CpuProfile::Serialize".p(),
            c"Invalid stream chunk size".p(),
        );
        let serializer = CpuProfileJSONSerializer::new(to_internal_cpu_profile(self.p()));
        serializer.serialize(stream);
    }
}

pub unsafe fn cpu_profile_serialize_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    CpuProfile::serialize(
        rt::this(Ptr::new(i0 as *mut CpuProfile)),
        Ptr::new(i1 as *mut OutputStream),
        CpuProfileSerializationFormat::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn cpu_profile_get_samples_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_samples_count(rt::this(Ptr::new(i0 as *mut CpuProfile)));
    r as usize
}

pub unsafe fn cpu_profiler_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::make(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        CpuProfilingNamingMode::from_raw(i1 as u32),
        CpuProfilingLoggingMode::from_raw(i2 as u32),
    );
    r.raw() as usize
}

pub unsafe fn cpu_profiling_options_construct_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
) -> usize {
    CpuProfilingOptions::construct(
        rt::this(Ptr::new(i0 as *mut CpuProfilingOptions)),
        CpuProfilingMode::from_raw(i1 as u32),
        i2 as u32,
        i3 as i32,
        rt::from_c_words::<MaybeLocal<Context>, 1>([i4]),
        CpuProfileSource::from_raw(i5 as u8),
    );
    0
}

pub unsafe fn cpu_profiling_options_raw_filter_context_for_cxx(i0: usize) -> usize {
    let r = CpuProfilingOptions::raw_filter_context(rt::this(Ptr::new(i0 as *mut CpuProfilingOptions)));
    r.raw() as usize
}

pub unsafe fn cpu_profiler_dispose_for_cxx(i0: usize) -> usize {
    v8_profiler::CpuProfiler::dispose(rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)));
    0
}

pub unsafe fn cpu_profiler_collect_sample_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_profiler::CpuProfiler::collect_sample(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<optional_2<usize>, 2>([i1, i2]),
    );
    0
}

pub unsafe fn cpu_profiler_set_sampling_interval_for_cxx(i0: usize, i1: usize) -> usize {
    v8_profiler::CpuProfiler::set_sampling_interval(rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)), i1 as i32);
    0
}

pub unsafe fn cpu_profiler_set_use_precise_sampling_for_cxx(i0: usize, i1: usize) -> usize {
    v8_profiler::CpuProfiler::set_use_precise_sampling(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        i1 as u8 != 0,
    );
    0
}

impl v8_profiler::CpuProfiler {
    /// Installs an embedder callback invoked as each sample is captured while
    /// this profiler is recording profiles. The pointer it returns is stored on
    /// the sample, and retrievable via CpuProfile::get_sample_context from every
    /// profile recorded by this profiler. Embedders wanting different extractors
    /// should use a separate CpuProfiler for each. Passing nullptr removes the
    /// extractor. See SampleContextExtractor for the signal-safety contract. This
    /// method must be called when there are no profiles being recorded.
    pub unsafe fn set_sample_context_extractor(
        &self,
        extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        self.p().cast::<CpuProfiler>().set_sample_context_extractor(extractor);
    }
}

pub unsafe fn cpu_profiler_set_sample_context_extractor_for_cxx(i0: usize, i1: usize) -> usize {
    v8_profiler::CpuProfiler::set_sample_context_extractor(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>>(i1),
    );
    0
}

pub unsafe fn cpu_profiler_start_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::start(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        Ptr::new(i1 as *mut CpuProfilingOptions),
        rt::from_c_words::<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>, 1>([i2]),
    );
    let w_r = rt::c_words::<CpuProfilingResult, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_for_cxx_string_cpu_profiling_options(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_profiler::CpuProfiler::start_string_cpu_profiling_options(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        Ptr::new(i2 as *mut CpuProfilingOptions),
        rt::from_c_words::<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>, 1>([i3]),
    );
    let w_r = rt::c_words::<CpuProfilingResult, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_for_cxx_string(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::start_string(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as u8 != 0,
    );
    let w_r = rt::c_words::<CpuProfilingResult, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_for_cxx_string_cpu_profiling_mode(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = v8_profiler::CpuProfiler::start_string_cpu_profiling_mode(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        CpuProfilingMode::from_raw(i2 as u32),
        i3 as u8 != 0,
        i4 as u32,
    );
    let w_r = rt::c_words::<CpuProfilingResult, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_profiling_for_cxx_cpu_profiling_options(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_profiler::CpuProfiler::start_profiling_cpu_profiling_options(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        Ptr::new(i2 as *mut CpuProfilingOptions),
        rt::from_c_words::<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>, 1>([i3]),
    );
    let w_r = rt::c_words::<CpuProfilingStatus, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_profiling_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::start_profiling(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as u8 != 0,
    );
    let w_r = rt::c_words::<CpuProfilingStatus, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_profiling_for_cxx_cpu_profiling_mode(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = v8_profiler::CpuProfiler::start_profiling_cpu_profiling_mode(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        CpuProfilingMode::from_raw(i2 as u32),
        i3 as u8 != 0,
        i4 as u32,
    );
    let w_r = rt::c_words::<CpuProfilingStatus, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_stop_profiling_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_profiler::CpuProfiler::stop_profiling(
        rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    r.raw() as usize
}

pub unsafe fn cpu_profiler_stop_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_profiler::CpuProfiler::stop(rt::this(Ptr::new(i0 as *mut v8_profiler::CpuProfiler)), i1 as u32);
    r.raw() as usize
}

pub unsafe fn cpu_profiler_use_detailed_source_positions_for_profiling_for_cxx(i0: usize) -> usize {
    v8_profiler::CpuProfiler::use_detailed_source_positions_for_profiling(Ptr::new(i0 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn code_event_get_code_start_address_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_start_address(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    r as usize
}

pub unsafe fn code_event_get_code_size_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_size(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    r as usize
}

pub unsafe fn code_event_get_function_name_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_function_name(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn code_event_get_script_name_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_script_name(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn code_event_get_script_line_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_script_line(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    r as usize
}

pub unsafe fn code_event_get_script_column_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_script_column(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    r as usize
}

pub unsafe fn code_event_get_code_type_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_type(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    let w_r = rt::c_words::<CodeEventType, 1>(r);
    w_r[0]
}

pub unsafe fn code_event_get_comment_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_comment(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    r.raw() as usize
}

pub unsafe fn code_event_get_previous_code_start_address_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_previous_code_start_address(rt::this(Ptr::new(i0 as *mut CodeEvent)));
    r as usize
}

pub unsafe fn code_event_get_code_event_type_name_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_event_type_name(CodeEventType::from_raw(i0 as u32));
    r.raw() as usize
}

pub unsafe fn code_event_handler_construct_for_cxx(i0: usize, i1: usize) -> usize {
    CodeEventHandler::construct(
        rt::this(Ptr::new(i0 as *mut CodeEventHandler)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
    );
    0
}

pub unsafe fn code_event_handler_destroy_for_cxx(i0: usize) -> usize {
    CodeEventHandler::destroy(rt::this(Ptr::new(i0 as *mut CodeEventHandler)));
    0
}

pub unsafe fn code_event_handler_destroy_delete_for_cxx(i0: usize) -> usize {
    Ptr::new(i0 as *mut CodeEventHandler).destroy();
    rt::operator_delete(Ptr::new(i0 as *mut CodeEventHandler).cast::<rt::c_void>());
    0
}

pub unsafe fn code_event_handler_enable_for_cxx(i0: usize) -> usize {
    CodeEventHandler::enable(rt::this(Ptr::new(i0 as *mut CodeEventHandler)));
    0
}

pub unsafe fn code_event_handler_disable_for_cxx(i0: usize) -> usize {
    CodeEventHandler::disable(rt::this(Ptr::new(i0 as *mut CodeEventHandler)));
    0
}

pub unsafe fn heap_graph_edge_get_type_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_type(rt::this(Ptr::new(i0 as *mut HeapGraphEdge)));
    let w_r = rt::c_words::<HeapGraphEdgeType, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_edge_get_name_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_name(rt::this(Ptr::new(i0 as *mut HeapGraphEdge)));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_edge_get_from_node_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_from_node(rt::this(Ptr::new(i0 as *mut HeapGraphEdge)));
    r.raw() as usize
}

pub unsafe fn heap_graph_edge_get_to_node_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_to_node(rt::this(Ptr::new(i0 as *mut HeapGraphEdge)));
    r.raw() as usize
}

pub unsafe fn heap_graph_node_get_type_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_type(rt::this(Ptr::new(i0 as *mut HeapGraphNode)));
    let w_r = rt::c_words::<HeapGraphNodeType, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_node_get_name_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_name(rt::this(Ptr::new(i0 as *mut HeapGraphNode)));
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_node_get_id_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_id(rt::this(Ptr::new(i0 as *mut HeapGraphNode)));
    r as usize
}

pub unsafe fn heap_graph_node_get_shallow_size_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_shallow_size(rt::this(Ptr::new(i0 as *mut HeapGraphNode)));
    r as usize
}

pub unsafe fn heap_graph_node_get_children_count_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_children_count(rt::this(Ptr::new(i0 as *mut HeapGraphNode)));
    r as usize
}

pub unsafe fn heap_graph_node_get_child_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapGraphNode::get_child(rt::this(Ptr::new(i0 as *mut HeapGraphNode)), i1 as i32);
    r.raw() as usize
}

pub unsafe fn heap_snapshot_delete_for_cxx(i0: usize) -> usize {
    HeapSnapshot::delete(rt::this(Ptr::new(i0 as *mut HeapSnapshot)));
    0
}

pub unsafe fn heap_snapshot_get_root_for_cxx(i0: usize) -> usize {
    let r = HeapSnapshot::get_root(rt::this(Ptr::new(i0 as *mut HeapSnapshot)));
    r.raw() as usize
}

pub unsafe fn heap_snapshot_get_node_by_id_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapSnapshot::get_node_by_id(rt::this(Ptr::new(i0 as *mut HeapSnapshot)), i1 as u32);
    r.raw() as usize
}

pub unsafe fn heap_snapshot_get_nodes_count_for_cxx(i0: usize) -> usize {
    let r = HeapSnapshot::get_nodes_count(rt::this(Ptr::new(i0 as *mut HeapSnapshot)));
    r as usize
}

pub unsafe fn heap_snapshot_get_node_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapSnapshot::get_node(rt::this(Ptr::new(i0 as *mut HeapSnapshot)), i1 as i32);
    r.raw() as usize
}

pub unsafe fn heap_snapshot_get_max_snapshot_js_object_id_for_cxx(i0: usize) -> usize {
    let r = HeapSnapshot::get_max_snapshot_js_object_id(rt::this(Ptr::new(i0 as *mut HeapSnapshot)));
    r as usize
}

impl HeapSnapshot {
    /// Prepare a serialized representation of the snapshot. The result
    /// is written into the stream provided in chunks of specified size.
    /// The total length of the serialized snapshot is unknown in
    /// advance, it can be roughly equal to JS heap size (that means,
    /// it can be really big - tens of megabytes).
    ///
    /// For the JSON format, heap contents are represented as an object
    /// with the following structure:
    ///
    /// {
    ///   snapshot: {
    ///     title: "...",
    ///     uid: nnn,
    ///     meta: { meta-info },
    ///     node_count: nnn,
    ///     edge_count: nnn
    ///   },
    ///   nodes: [nodes array],
    ///   edges: [edges array],
    ///   strings: [strings array]
    /// }
    ///
    /// Nodes reference strings, other nodes, and edges by their indexes
    /// in corresponding arrays.
    pub unsafe fn serialize(&self, stream: Ptr<OutputStream>, format: HeapSnapshotSerializationFormat) {
        Utils::api_check(
            matches!(format, HeapSnapshotSerializationFormat::JSON),
            c"v8::HeapSnapshot::Serialize".p(),
            c"Unknown serialization format".p(),
        );
        Utils::api_check(
            ((*stream.cast::<Ptr<OutputStreamVtable>>()).get_chunk_size)(stream.raw()) > 0,
            c"v8::HeapSnapshot::Serialize".p(),
            c"Invalid stream chunk size".p(),
        );
        rt::object!(serializer = HeapSnapshotJSONSerializer::construct(to_internal_heap_snapshot(self.p())));
        serializer.serialize(stream);
    }
}

pub unsafe fn heap_snapshot_serialize_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapSnapshot::serialize(
        rt::this(Ptr::new(i0 as *mut HeapSnapshot)),
        Ptr::new(i1 as *mut OutputStream),
        HeapSnapshotSerializationFormat::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn heap_profiler_get_snapshot_count_for_cxx(i0: usize) -> usize {
    let r = HeapProfiler::get_snapshot_count(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    r as usize
}

pub unsafe fn heap_profiler_query_objects_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    HeapProfiler::query_objects(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        rt::from_c_words::<Local<Context>, 1>([i1]),
        Ptr::new(i2 as *mut QueryObjectPredicate),
        Ptr::new(i3 as *mut VectorObjectGlobal),
    );
    0
}

pub unsafe fn heap_profiler_get_heap_snapshot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::get_heap_snapshot(rt::this(Ptr::new(i0 as *mut HeapProfiler)), i1 as i32);
    r.raw() as usize
}

pub unsafe fn heap_profiler_get_object_id_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::get_object_id(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn heap_profiler_get_object_id_for_cxx_void(i0: usize, i1: usize) -> usize {
    let r =
        HeapProfiler::get_object_id_void(rt::this(Ptr::new(i0 as *mut HeapProfiler)), Ptr::new(i1 as *mut rt::c_void));
    r as usize
}

pub unsafe fn heap_profiler_find_object_by_id_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::find_object_by_id(rt::this(Ptr::new(i0 as *mut HeapProfiler)), i1 as u32);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_profiler_clear_object_ids_for_cxx(i0: usize) -> usize {
    HeapProfiler::clear_object_ids(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    0
}

pub unsafe fn heap_profiler_take_heap_snapshot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::take_heap_snapshot(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        Ptr::new(i1 as *mut HeapSnapshotOptions),
    );
    r.raw() as usize
}

pub unsafe fn heap_profiler_take_heap_snapshot_for_cxx_activity_control(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = HeapProfiler::take_heap_snapshot_activity_control(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        Ptr::new(i1 as *mut ActivityControl),
        Ptr::new(i2 as *mut HeapProfilerContextNameResolver),
        i3 as u8 != 0,
        i4 as u8 != 0,
    );
    r.raw() as usize
}

pub unsafe fn heap_profiler_get_detached_js_wrapper_objects_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::get_detached_js_wrapper_objects(
        rt::this(Ptr::new(i1 as *mut HeapProfiler)),
        Ptr::new(i0 as *mut VectorValueLocal),
    );
    i0
}

pub unsafe fn heap_profiler_start_tracking_heap_objects_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::start_tracking_heap_objects(rt::this(Ptr::new(i0 as *mut HeapProfiler)), i1 as u8 != 0);
    0
}

pub unsafe fn heap_profiler_stop_tracking_heap_objects_for_cxx(i0: usize) -> usize {
    HeapProfiler::stop_tracking_heap_objects(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    0
}

pub unsafe fn heap_profiler_get_heap_stats_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = HeapProfiler::get_heap_stats(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        Ptr::new(i1 as *mut OutputStream),
        Ptr::new(i2 as *mut isize),
    );
    r as usize
}

impl HeapProfiler {
    /// Starts gathering a sampling heap profile. A sampling heap profile is
    /// similar to tcmalloc's heap profiler and Go's mprof. It samples object
    /// allocations and builds an online 'sampling' heap profile. At any point in
    /// time, this profile is expected to be a representative sample of objects
    /// currently live in the system. Each sampled allocation includes the stack
    /// trace at the time of allocation, which makes this really useful for memory
    /// leak detection.
    ///
    /// This mechanism is intended to be cheap enough that it can be used in
    /// production with minimal performance overhead.
    ///
    /// Allocations are sampled using a randomized Poisson process. On average, one
    /// allocation will be sampled every |sample_interval| bytes allocated. The
    /// |stack_depth| parameter controls the maximum number of stack frames to be
    /// captured on each allocation.
    ///
    /// NOTE: Support for native allocations doesn't exist yet, but is anticipated
    /// in the future.
    ///
    /// Objects allocated before the sampling is started will not be included in
    /// the profile.
    ///
    /// If |sample_context_extractor| is set, it is called on the isolate's thread
    /// for each sampled allocation, and its result is stored in
    /// AllocationProfile::Sample::context. Because it runs while the allocation is
    /// being sampled, it MUST NOT run JavaScript, allocate on a managed heap
    /// (including cppgc) or call into the HeapProfiler. It may create local
    /// handles. It may use Map::Get(Local<Value>, bool*) to read a Map.
    ///
    /// Returns false if a sampling heap profiler is already running.
    pub unsafe fn start_sampling_heap_profiler(
        &self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) -> bool {
        self.p().cast::<heap_profiler::HeapProfiler>().start_sampling_heap_profiler(
            sample_interval,
            stack_depth,
            flags,
            sample_context_extractor,
        )
    }
}

pub unsafe fn heap_profiler_start_sampling_heap_profiler_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = HeapProfiler::start_sampling_heap_profiler(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        i1 as usize,
        i2 as i32,
        i3 as SamplingFlags,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>>(i4),
    );
    r as usize
}

pub unsafe fn heap_profiler_stop_sampling_heap_profiler_for_cxx(i0: usize) -> usize {
    HeapProfiler::stop_sampling_heap_profiler(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    0
}

pub unsafe fn heap_profiler_set_sampling_heap_profiler_interval_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::set_sampling_heap_profiler_interval(rt::this(Ptr::new(i0 as *mut HeapProfiler)), i1 as usize);
    0
}

pub unsafe fn heap_profiler_get_sampling_heap_profiler_samples_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::get_sampling_heap_profiler_samples(
        rt::this(Ptr::new(i1 as *mut HeapProfiler)),
        Ptr::new(i0 as *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>),
    );
    i0
}

pub unsafe fn heap_profiler_get_allocation_profile_for_cxx(i0: usize) -> usize {
    let r = HeapProfiler::get_allocation_profile(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    r.raw() as usize
}

pub unsafe fn heap_profiler_delete_all_heap_snapshots_for_cxx(i0: usize) -> usize {
    HeapProfiler::delete_all_heap_snapshots(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    0
}

impl EmbedderGraph {
    /// Returns a node corresponding to the given V8 value. Ownership is not
    /// transferred. The result pointer is valid while the graph is alive.
    ///
    /// For API compatibility, this default implementation just checks that the
    /// data is a v8::Value and forward it to the variant that takes v8::Value,
    /// which is currently required to be implemented. In the future we'll remove
    /// the v8::Value variant, and make this variant that takes v8::Data abstract
    /// instead. If the embedder subclasses v8::EmbedderGraph and also use
    /// v8::TracedReference<v8::Data>, they must override this variant.
    pub unsafe fn v8_node(&self, data: Ptr<Local<Data>>) -> Ptr<EmbedderGraphNode> {
        check!(data.is_value(), c"data->IsValue()");
        Ptr::new(((*self.p().cast::<Ptr<EmbedderGraphVtable>>()).v8_node)(
            self.p().raw(),
            Ptr::to(&mut data.as_value()).raw(),
        ))
    }
}

pub unsafe fn embedder_graph_v8_node_for_cxx(i0: usize, i1: usize) -> usize {
    let r = EmbedderGraph::v8_node(rt::this(Ptr::new(i0 as *mut EmbedderGraph)), Ptr::new(i1 as *mut Local<Data>));
    r.raw() as usize
}

impl HeapProfiler {
    pub unsafe fn add_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().add_build_embedder_graph_callback(callback, data);
    }
}

pub unsafe fn heap_profiler_add_build_embedder_graph_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapProfiler::add_build_embedder_graph_callback(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>(
            i1,
        ),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl HeapProfiler {
    pub unsafe fn remove_build_embedder_graph_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().remove_build_embedder_graph_callback(callback, data);
    }
}

pub unsafe fn heap_profiler_remove_build_embedder_graph_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapProfiler::remove_build_embedder_graph_callback(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>(
            i1,
        ),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

impl HeapProfiler {
    pub unsafe fn set_get_detachedness_callback(
        &self,
        callback: Option<
            unsafe extern "C" fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8,
        >,
        data: Ptr<rt::c_void>,
    ) {
        self.p().cast::<heap_profiler::HeapProfiler>().set_get_detachedness_callback(callback, data);
    }
}

pub unsafe fn heap_profiler_set_get_detachedness_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapProfiler::set_get_detachedness_callback(
        rt::this(Ptr::new(i0 as *mut HeapProfiler)),
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        >(i1),
        Ptr::new(i2 as *mut rt::c_void),
    );
    0
}

pub unsafe fn heap_profiler_is_taking_snapshot_for_cxx(i0: usize) -> usize {
    let r = HeapProfiler::is_taking_snapshot(rt::this(Ptr::new(i0 as *mut HeapProfiler)));
    r as usize
}

pub unsafe fn heap_profiler_copy_name_for_heap_snapshot_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        HeapProfiler::copy_name_for_heap_snapshot(rt::this(Ptr::new(i0 as *mut HeapProfiler)), Ptr::new(i1 as *mut i8));
    r.raw() as usize
}

pub unsafe fn embedder_state_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    EmbedderStateScope::construct(
        rt::this(Ptr::new(i0 as *mut EmbedderStateScope)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Context>, 1>([i2]),
        i3 as EmbedderStateTag,
    );
    0
}

pub unsafe fn embedder_state_scope_destroy_for_cxx(i0: usize) -> usize {
    EmbedderStateScope::destroy(rt::this(Ptr::new(i0 as *mut EmbedderStateScope)));
    0
}

pub unsafe fn traced_reference_base_check_value_for_cxx(i0: usize) -> usize {
    TracedReferenceBase::check_value(rt::this(Ptr::new(i0 as *mut TracedReferenceBase)));
    0
}

pub unsafe fn c_function_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    CFunction::construct(
        rt::this(Ptr::new(i0 as *mut CFunction)),
        Ptr::new(i1 as *mut rt::c_void),
        Ptr::new(i2 as *mut CFunctionInfo),
    );
    0
}

pub unsafe fn c_function_info_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    CFunctionInfo::construct(
        rt::this(Ptr::new(i0 as *mut CFunctionInfo)),
        Ptr::new(i1 as *mut CTypeInfo),
        i2 as u32,
        Ptr::new(i3 as *mut CTypeInfo),
        Int64Representation::from_raw(i4 as u8),
    );
    0
}

pub unsafe fn c_function_info_argument_info_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CFunctionInfo::argument_info(rt::this(Ptr::new(i0 as *mut CFunctionInfo)), i1 as u32);
    r.raw() as usize
}

pub unsafe fn get_function_template_data_v2_for_cxx(i0: usize, i1: usize) -> usize {
    let r = get_function_template_data_v2(
        Ptr::new(i0 as *mut v8_isolate::Isolate),
        rt::from_c_words::<Local<Data>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn register_state_construct_for_cxx(i0: usize) -> usize {
    RegisterState::construct(rt::this(Ptr::new(i0 as *mut RegisterState)));
    0
}

pub unsafe fn register_state_destroy_for_cxx(i0: usize) -> usize {
    RegisterState::destroy(rt::this(Ptr::new(i0 as *mut RegisterState)));
    0
}

pub unsafe fn register_state_construct_copy_for_cxx(i0: usize, i1: usize) -> usize {
    RegisterState::construct_copy(rt::this(Ptr::new(i0 as *mut RegisterState)), Ptr::new(i1 as *mut RegisterState));
    0
}

pub unsafe fn register_state_assign_for_cxx(i0: usize, i1: usize) -> usize {
    let r = RegisterState::assign(rt::this(Ptr::new(i0 as *mut RegisterState)), Ptr::new(i1 as *mut RegisterState));
    r.raw() as usize
}

/// This is a wrapper function called from CallApiGetter builtin when profiling
/// or side-effect checking is enabled. It's supposed to set up the runtime
/// call stats scope and check if the getter has side-effects in case debugger
/// enabled the side-effects checking mode.
pub unsafe fn invoke_accessor_getter_callback(
    property: Local<v8_primitive::Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) {
    // Leaving JavaScript.
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let accessor_info = PropertyCallbackArguments::get_accessor_info(info);
    let getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>>(
            accessor_info.getter(IsolateForSandbox::from_isolate(i_isolate)),
        );
    if i_isolate.should_check_side_effects() {
        let receiver_check_unsupported = DirectHandle::<Object, Handle<Object>>::new();
        if !i_isolate.debug().perform_side_effect_check_for_accessor(
            accessor_info,
            receiver_check_unsupported,
            AccessorComponent::ACCESSOR_GETTER,
        ) {
            return;
        }
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(getter),
            ExceptionContext::AttributeGet,
            info.cast()
        )
    );
    rt::known(getter)(rt::same_bytes(property), info.raw());
}

/// This is a wrapper function called from CallNamedInterceptorGetter builtin
/// when profiling or side-effect checking is enabled. It's supposed to set up
/// the runtime call stats scope and check if the getter has side-effects
/// in case debugger enabled the side-effects checking mode.
pub unsafe fn invoke_named_interceptor_getter_callback(
    property: Local<v8_primitive::Name>,
    info: Ptr<PropertyCallbackInfo<Value>>,
) -> Intercepted {
    // Leaving JavaScript.
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let interceptor_info = PropertyCallbackArguments::get_interceptor_info(info);
    let getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>>(
            interceptor_info.named_getter(IsolateForSandbox::from_isolate(i_isolate)),
        );
    if i_isolate.should_check_side_effects()
        && !i_isolate.debug().perform_side_effect_check_for_interceptor(interceptor_info)
    {
        return Intercepted::Yes;
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(getter),
            ExceptionContext::NamedGetter,
            info.cast()
        )
    );
    let intercepted = Intercepted::from_raw(rt::known(getter)(rt::same_bytes(property), info.raw()));
    intercepted
}

/// This is a wrapper function called from CallNamedInterceptorSetter builtin
/// when profiling or side-effect checking is enabled. It's supposed to set up
/// the runtime call stats scope and check if the setter has side-effects
/// in case debugger enabled the side-effects checking mode.
pub unsafe fn invoke_named_interceptor_setter_callback(
    property: Local<v8_primitive::Name>,
    value: Local<Value>,
    info: Ptr<PropertyCallbackInfo<Boolean>>,
) -> Intercepted {
    // Leaving JavaScript.
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let interceptor_info = PropertyCallbackArguments::get_interceptor_info(info);
    let setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>) -> u32> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>) -> u32>>(
            interceptor_info.named_setter(IsolateForSandbox::from_isolate(i_isolate)),
        );
    if i_isolate.should_check_side_effects()
        && !i_isolate.debug().perform_side_effect_check_for_interceptor(interceptor_info)
    {
        return Intercepted::Yes;
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(setter),
            ExceptionContext::NamedSetter,
            info.cast()
        )
    );
    let intercepted =
        Intercepted::from_raw(rt::known(setter)(rt::same_bytes(property), rt::same_bytes(value), info.raw()));
    intercepted
}

#[inline]
pub unsafe fn invoke_function_callback(info: Ptr<FunctionCallbackInfo<Value>>, mode: CallApiCallbackMode) {
    let i_isolate = info.get_isolate().cast::<Isolate>();
    let fti = get_target_function_template_info(info);
    let callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(
            fti.callback(IsolateForSandbox::from_isolate(i_isolate)),
        );
    match mode {
        CallApiCallbackMode::Generic => {
            if i_isolate.should_check_side_effects() {
                if !i_isolate.debug().perform_side_effect_check_for_callback(handle(fti, i_isolate)) {
                    // Failed side effect check.
                    return;
                }
            }
        }
        CallApiCallbackMode::Optimized => {
            // call_function builtin should deoptimize an optimized function when
            // side effects checking is enabled, so we don't have to handle side
            // effects checking in the optimized version of the builtin.
        }
        CallApiCallbackMode::OptimizedNoProfiling => {
            // This mode doesn't call invoke_function_callback.
            unreachable!();
        }
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(callback),
            if info.is_construct_call() { ExceptionContext::Constructor } else { ExceptionContext::Operation },
            info.cast()
        )
    );
    rt::known(callback)(info.raw());
}

pub unsafe fn external_memory_accounter_destroy_for_cxx(i0: usize) -> usize {
    ExternalMemoryAccounter::destroy(rt::this(Ptr::new(i0 as *mut ExternalMemoryAccounter)));
    0
}

pub unsafe fn external_memory_accounter_construct_move_for_cxx(i0: usize, i1: usize) -> usize {
    ExternalMemoryAccounter::construct_move(
        rt::this(Ptr::new(i0 as *mut ExternalMemoryAccounter)),
        Ptr::new(i1 as *mut ExternalMemoryAccounter),
    );
    0
}

pub unsafe fn external_memory_accounter_assign_move_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ExternalMemoryAccounter::assign_move(
        rt::this(Ptr::new(i0 as *mut ExternalMemoryAccounter)),
        Ptr::new(i1 as *mut ExternalMemoryAccounter),
    );
    r.raw() as usize
}

pub unsafe fn external_memory_accounter_increase_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ExternalMemoryAccounter::increase(
        rt::this(Ptr::new(i0 as *mut ExternalMemoryAccounter)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as usize,
    );
    0
}

pub unsafe fn external_memory_accounter_update_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ExternalMemoryAccounter::update(
        rt::this(Ptr::new(i0 as *mut ExternalMemoryAccounter)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as isize,
    );
    0
}

pub unsafe fn external_memory_accounter_decrease_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ExternalMemoryAccounter::decrease(
        rt::this(Ptr::new(i0 as *mut ExternalMemoryAccounter)),
        Ptr::new(i1 as *mut v8_isolate::Isolate),
        i2 as usize,
    );
    0
}

pub unsafe fn external_memory_accounter_get_total_amount_of_external_allocated_memory_for_testing_for_cxx(
    i0: usize,
) -> usize {
    let r = ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(Ptr::new(
        i0 as *mut v8_isolate::Isolate,
    ));
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        Ptr::new(i1 as *mut i32),
        i2 as u32,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer_u32(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        Ptr::new(i1 as *mut u32),
        i2 as u32,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx_f32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer_f32(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        Ptr::new(i1 as *mut f32),
        i2 as u32,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx_f64(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer_f64(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        Ptr::new(i1 as *mut f64),
        i2 as u32,
    );
    r as usize
}

pub unsafe fn source_location_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    SourceLocation::to_string(rt::this(Ptr::new(i1 as *mut SourceLocation)), Ptr::new(i0 as *mut string));
    i0
}
