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
use crate::include::v8_platform::{AllocatorVtable, PlatformVtable, TaskRunnerVtable, TracingControllerVtable};
use crate::include::v8_primitive::{
    ExternalOneByteStringResourceVtable, ExternalStringResourceBaseVtable, ExternalStringResourceVtable,
};
use crate::include::v8_profiler::{EmbedderGraphVtable, OutputStreamVtable};
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;
use crate::lib::functional::function_8_2;
use crate::src::base::logging::unreachable;

impl RegisteredExtension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Extension, default_delete<Extension>>::destroy_extension(&raw mut (*this).extension);
    }
}

pub unsafe extern "C" fn invoke_accessor_getter_callback_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    invoke_accessor_getter_callback(rt::same_bytes(p0), p1)
}

pub unsafe extern "C" fn invoke_named_interceptor_getter_callback_c(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    invoke_named_interceptor_getter_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe extern "C" fn invoke_named_interceptor_setter_callback_c(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    invoke_named_interceptor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe extern "C" fn invoke_function_callback_generic_c(p0: *const FunctionCallbackInfo<Value>) {
    invoke_function_callback_generic(p0)
}

pub unsafe extern "C" fn invoke_function_callback_optimized_c(p0: *const FunctionCallbackInfo<Value>) {
    invoke_function_callback_optimized(p0)
}

#[inline]
pub unsafe fn to_c_data_api_access_check_callback_tag(
    isolate: *mut Isolate,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(usize, usize, usize) -> bool> {
    if obj.base.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, usize, usize) -> bool>>(
        Foreign::foreign_address_with_isolate::<{ API_ACCESS_CHECK_CALLBACK_TAG }>(
            cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(obj).arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ),
    )
}

#[inline]
pub unsafe fn to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
    isolate: *mut Isolate,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(usize) -> isize> {
    if obj.base.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize) -> isize>>(Foreign::foreign_address_with_isolate::<
        { API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG },
    >(
        cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(obj).arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    ))
}

#[inline]
pub unsafe fn to_c_data(
    isolate: *mut Isolate,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)> {
    if obj.base.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>>(
        Foreign::foreign_address_with_isolate::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }>(
            cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(obj).arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ),
    )
}

#[inline]
pub unsafe fn to_c_data_microtask_callback_tag(
    isolate: *mut Isolate,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(usize)> {
    if obj.base.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize)>>(Foreign::foreign_address_with_isolate::<
        { MICROTASK_CALLBACK_TAG },
    >(
        cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(obj).arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    ))
}

#[inline]
pub unsafe fn to_c_data_message_listener_tag(
    isolate: *mut Isolate,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(usize, usize)> {
    if obj.base.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, usize)>>(Foreign::foreign_address_with_isolate::<
        { MESSAGE_LISTENER_TAG },
    >(
        cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(obj).arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    ))
}

#[inline]
pub unsafe fn to_c_data_microtask_callback_tag_2(
    isolate: *mut Isolate,
    obj: TaggedObject,
) -> Option<unsafe extern "C" fn(*mut rt::c_void)> {
    if obj.base.eq(Smi::zero().base) {
        return None;
    }
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(Foreign::foreign_address_with_isolate::<
        { MICROTASK_CALLBACK_TAG },
    >(
        cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(obj).arrow(),
        IsolateForSandbox::new::<Isolate>(isolate),
    ))
}

#[inline]
pub unsafe fn from_c_data(
    isolate: *mut Isolate,
    obj: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>,
) -> DirectHandle<Union<Smi, Foreign>> {
    if obj.is_none() {
        return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::zero(), isolate));
    }
    DirectHandle::from_handle_foreign(Factory::new_foreign::<{ API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG }>(
        Isolate::factory(isolate),
        rt::fn_address(obj),
        AllocationType::Young,
    ))
}

#[inline]
pub unsafe fn from_c_data_api_access_check_callback_tag(
    isolate: *mut Isolate,
    obj: Option<unsafe extern "C" fn(usize, usize, usize) -> bool>,
) -> DirectHandle<Union<Smi, Foreign>> {
    if obj.is_none() {
        return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::zero(), isolate));
    }
    DirectHandle::from_handle_foreign(Factory::new_foreign::<{ API_ACCESS_CHECK_CALLBACK_TAG }>(
        Isolate::factory(isolate),
        rt::fn_address(obj),
        AllocationType::Young,
    ))
}

#[inline]
pub unsafe fn from_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
    isolate: *mut Isolate,
    obj: Option<unsafe extern "C" fn(usize) -> isize>,
) -> DirectHandle<Union<Smi, Foreign>> {
    if obj.is_none() {
        return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::zero(), isolate));
    }
    DirectHandle::from_handle_foreign(Factory::new_foreign::<
        { API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG },
    >(Isolate::factory(isolate), rt::fn_address(obj), AllocationType::Young))
}

#[inline]
pub unsafe fn from_c_data_message_listener_tag(
    isolate: *mut Isolate,
    obj: Option<unsafe extern "C" fn(usize, usize)>,
) -> DirectHandle<Union<Smi, Foreign>> {
    if obj.is_none() {
        return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::zero(), isolate));
    }
    DirectHandle::from_handle_foreign(Factory::new_foreign::<{ MESSAGE_LISTENER_TAG }>(
        Isolate::factory(isolate),
        rt::fn_address(obj),
        AllocationType::Young,
    ))
}

pub unsafe fn to_external_pointer_tag_for_cxx(i0: usize) -> usize {
    let r = to_external_pointer_tag(i0 as u16);
    r as usize
}

pub static G_OOM_ERROR_CALLBACK: rt::Global<Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>> =
    rt::Global::new(None);

impl Utils {
    #[inline(never)]
    pub unsafe fn report_api_failure(location: *const i8, message: *const i8) {
        let i_isolate = Isolate::try_get_current();
        let mut callback: Option<unsafe extern "C" fn(*const i8, *const i8)> = None;
        if !i_isolate.is_null() {
            callback = Isolate::exception_behavior(i_isolate);
        }
        if callback.is_none() {
            OS::print_error(c"\n#\n# Fatal error in %s\n# %s\n#\n\n".as_ptr(), rt::va!(location, message));
            OS::abort();
        } else {
            rt::known(callback)(location, message);
        }
        Isolate::signal_fatal_error(i_isolate);
    }
}

pub unsafe fn v8_set_snapshot_data_blob_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_snapshot_data_blob(i0 as *mut StartupData);
    0
}

impl ArrayBufferAllocator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).allocator as *const *const AllocatorVtable)).allocate)((*this).allocator, length)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**(this as *const *const ArrayBufferAllocatorVtable)).allocate)(this, length)
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        ((**((*this).allocator as *const *const AllocatorVtable)).free)((*this).allocator, data);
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

unsafe extern "C" fn array_buffer_allocator_vtable_destroy(p0: *mut ArrayBufferAllocator) {
    ArrayBufferAllocator::destroy(p0)
}

unsafe extern "C" fn array_buffer_allocator_vtable_delete(p0: *mut ArrayBufferAllocator) {
    ArrayBufferAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn array_buffer_allocator_vtable_allocate(
    p0: *mut ArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    ArrayBufferAllocator::allocate(p0, p1)
}

unsafe extern "C" fn array_buffer_allocator_vtable_allocate_uninitialized(
    p0: *mut ArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    ArrayBufferAllocator::allocate_uninitialized(p0, p1)
}

unsafe extern "C" fn array_buffer_allocator_vtable_free(p0: *mut ArrayBufferAllocator, p1: *mut rt::c_void, p2: usize) {
    ArrayBufferAllocator::free(p0, p1, p2)
}

unsafe extern "C" fn array_buffer_allocator_vtable_max_allocation_size(p0: *const ArrayBufferAllocator) -> usize {
    v8_array_buffer::ArrayBufferAllocator::max_allocation_size(p0 as *const v8_array_buffer::ArrayBufferAllocator)
}

unsafe extern "C" fn array_buffer_allocator_vtable_get_page_allocator(
    p0: *mut ArrayBufferAllocator,
) -> *mut PageAllocator {
    ArrayBufferAllocator::get_page_allocator(p0)
}

pub static ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
        i0 as *mut SnapshotCreator,
        i1 as *mut v8_isolate::Isolate,
        i2 as *const isize,
        i3 as *const StartupData,
        i4 as u8 != 0,
    );
    0
}

pub unsafe fn snapshot_creator_construct_for_cxx_with_external_references(i0: usize, i1: usize, i2: usize) -> usize {
    SnapshotCreator::construct_with_external_references(
        i0 as *mut SnapshotCreator,
        i1 as *const isize,
        i2 as *const StartupData,
    );
    0
}

pub unsafe fn snapshot_creator_construct_for_cxx(i0: usize, i1: usize) -> usize {
    SnapshotCreator::construct(i0 as *mut SnapshotCreator, i1 as *const CreateParams);
    0
}

pub unsafe fn snapshot_creator_construct_for_cxx_with_isolate(i0: usize, i1: usize, i2: usize) -> usize {
    SnapshotCreator::construct_with_isolate(
        i0 as *mut SnapshotCreator,
        i1 as *mut v8_isolate::Isolate,
        i2 as *const CreateParams,
    );
    0
}

pub unsafe fn snapshot_creator_destroy_for_cxx(i0: usize) -> usize {
    SnapshotCreator::destroy(i0 as *mut SnapshotCreator);
    0
}

pub unsafe fn snapshot_creator_get_isolate_for_cxx(i0: usize) -> usize {
    let r = SnapshotCreator::get_isolate(i0 as *mut SnapshotCreator);
    r as usize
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
        i0 as *mut SnapshotCreator,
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
        i0 as *mut SnapshotCreator,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<SerializeInternalFieldsCallback, 2>([i2, i3]),
        rt::from_c_words::<SerializeContextDataCallback, 2>([i4, i5]),
        rt::from_c_words::<SerializeAPIWrapperCallback, 2>([s0, s1]),
    );
    r as usize
}

pub unsafe fn snapshot_creator_add_data_for_cxx(i0: usize, i1: usize) -> usize {
    let r = SnapshotCreator::add_data_usize(i0 as *mut SnapshotCreator, i1 as usize);
    r as usize
}

pub unsafe fn snapshot_creator_add_data_for_cxx_context(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SnapshotCreator::add_data_context_usize(
        i0 as *mut SnapshotCreator,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as usize,
    );
    r as usize
}

pub unsafe fn snapshot_creator_create_blob_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = SnapshotCreator::create_blob(i0 as *mut SnapshotCreator, FunctionCodeHandling::from_raw(i1 as i32));
    rt::c_words::<StartupData, 2>(r)
}

pub unsafe fn startup_data_can_be_rehashed_for_cxx(i0: usize) -> usize {
    let r = StartupData::can_be_rehashed(i0 as *const StartupData);
    r as usize
}

pub unsafe fn startup_data_is_valid_for_cxx(i0: usize) -> usize {
    let r = StartupData::is_valid(i0 as *const StartupData);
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
        set: Option<unsafe extern "C" fn(*mut rt::c_void, string_view)>,
    ) {
        V8::set_crash_key_callbacks(allocate, set);
    }
}

pub unsafe fn v8_set_crash_key_callbacks_for_cxx(i0: usize, i1: usize) -> usize {
    v8_initialization::V8::set_crash_key_callbacks(
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, i32) -> *mut rt::c_void>>(i0),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, string_view)>>(i1),
    );
    0
}

pub unsafe fn v8_set_flags_from_string_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::set_flags_from_string(i0 as *const i8);
    0
}

pub unsafe fn v8_set_flags_from_string_for_cxx_with_length(i0: usize, i1: usize) -> usize {
    v8_initialization::V8::set_flags_from_string_with_length(i0 as *const i8, i1 as usize);
    0
}

pub unsafe fn v8_set_flags_from_command_line_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_initialization::V8::set_flags_from_command_line(i0 as *mut i32, i1 as *mut *mut i8, i2 as u8 != 0);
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

unsafe extern "C" fn extension_resource_vtable_destroy(p0: *mut ExtensionResource) { ExtensionResource::destroy(p0) }

unsafe extern "C" fn extension_resource_vtable_delete(p0: *mut ExtensionResource) {
    ExtensionResource::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn extension_resource_vtable_is_cacheable(p0: *const ExtensionResource) -> bool {
    ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn extension_resource_vtable_unaccount(p0: *mut ExtensionResource, p1: *mut v8_isolate::Isolate) {
    ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
}

unsafe extern "C" fn extension_resource_vtable_estimate_memory_usage(p0: *const ExtensionResource) -> usize {
    ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn extension_resource_vtable_estimate_shared_memory_usage(
    p0: *const ExtensionResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
}

unsafe extern "C" fn extension_resource_vtable_dispose(p0: *mut ExtensionResource) { ExtensionResource::dispose(p0) }

unsafe extern "C" fn extension_resource_vtable_lock(p0: *const ExtensionResource) {
    ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn extension_resource_vtable_unlock(p0: *const ExtensionResource) {
    ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn extension_resource_vtable_data(p0: *const ExtensionResource) -> *const i8 {
    ExtensionResource::data(p0)
}

unsafe extern "C" fn extension_resource_vtable_length(p0: *const ExtensionResource) -> usize {
    ExtensionResource::length(p0)
}

pub static EXTENSION_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExtensionResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
        i0 as *mut Extension,
        i1 as *const i8,
        i2 as *const i8,
        i3 as i32,
        i4 as *mut *const i8,
        i5 as i32,
    );
    0
}

pub unsafe fn resource_constraints_configure_defaults_from_heap_size_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ResourceConstraints::configure_defaults_from_heap_size(i0 as *mut ResourceConstraints, i1 as usize, i2 as usize);
    0
}

pub unsafe fn resource_constraints_configure_defaults_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ResourceConstraints::configure_defaults(i0 as *mut ResourceConstraints, i1 as usize, i2 as usize);
    0
}

impl Internals {
    /// Returns v8::Isolate::Current(), but without needing to include the
    /// v8-isolate.h header.
    pub unsafe fn get_current_isolate() -> *mut v8_isolate::Isolate { v8_isolate::Isolate::get_current() }
}

pub unsafe fn internals_get_current_isolate_for_cxx() -> usize {
    let r = Internals::get_current_isolate();
    r as usize
}

pub unsafe fn verify_handle_is_non_empty_for_cxx(i0: usize) -> usize {
    verify_handle_is_non_empty(i0 as u8 != 0);
    0
}

pub unsafe fn globalize_traced_reference_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = globalize_traced_reference(
        i0 as *mut Isolate,
        i1 as usize,
        i2 as *mut usize,
        TracedReferenceStoreMode::from_raw(i3 as i32),
        TracedReferenceHandling::from_raw(i4 as i32),
    );
    r as usize
}

pub unsafe fn move_traced_reference_for_cxx(i0: usize, i1: usize) -> usize {
    move_traced_reference(i0 as *mut *mut usize, i1 as *mut *mut usize);
    0
}

pub unsafe fn copy_traced_reference_for_cxx(i0: usize, i1: usize) -> usize {
    copy_traced_reference(i0 as *const *const usize, i1 as *mut *mut usize);
    0
}

pub unsafe fn dispose_traced_reference_for_cxx(i0: usize) -> usize {
    dispose_traced_reference(i0 as *mut usize);
    0
}

pub unsafe fn globalize_reference_for_cxx(i0: usize, i1: usize) -> usize {
    let r = globalize_reference(i0 as *mut Isolate, i1 as usize);
    r as usize
}

pub unsafe fn copy_global_reference_for_cxx(i0: usize) -> usize {
    let r = copy_global_reference(i0 as *mut usize);
    r as usize
}

pub unsafe fn move_global_reference_for_cxx(i0: usize, i1: usize) -> usize {
    move_global_reference(i0 as *mut *mut usize, i1 as *mut *mut usize);
    0
}

pub unsafe fn make_weak_for_cxx_usize(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    make_weak_usize(
        i0 as *mut usize,
        i1 as *mut rt::c_void,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(i2),
        WeakCallbackType::from_raw(i3 as i32),
    );
    0
}

pub unsafe fn make_weak_usize(
    location: *mut usize,
    parameter: *mut rt::c_void,
    weak_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
    type_: WeakCallbackType,
) {
    GlobalHandles::make_weak_usize(location, parameter, weak_callback, type_);
}

pub unsafe fn make_weak_for_cxx(i0: usize) -> usize {
    make_weak(i0 as *mut *mut usize);
    0
}

pub unsafe fn clear_weak_for_cxx(i0: usize) -> usize {
    let r = clear_weak(i0 as *mut usize);
    r as usize
}

pub unsafe fn annotate_strong_retainer_for_cxx(i0: usize, i1: usize) -> usize {
    annotate_strong_retainer(i0 as *mut usize, i1 as *const i8);
    0
}

pub unsafe fn dispose_global_for_cxx(i0: usize) -> usize {
    dispose_global(i0 as *mut usize);
    0
}

pub unsafe fn eternalize_for_cxx(i0: usize, i1: usize) -> usize {
    let r = eternalize(i0 as *mut v8_isolate::Isolate, i1 as *mut Value);
    r as usize
}

pub unsafe fn from_just_is_nothing_for_cxx() -> usize {
    from_just_is_nothing();
    0
}

/// Called when to_checked is called on an empty Maybe.
pub unsafe fn from_just_is_nothing() {
    Utils::api_check(false, c"v8::FromJust".as_ptr(), c"Maybe value is Nothing".as_ptr());
}

pub unsafe fn to_local_empty_for_cxx() -> usize {
    to_local_empty();
    0
}

/// Called when to_local_checked is called on an empty Local.
pub unsafe fn to_local_empty() {
    Utils::api_check(false, c"v8::ToLocalChecked".as_ptr(), c"Empty MaybeLocal".as_ptr());
}

pub unsafe fn internal_field_out_of_bounds_for_cxx(i0: usize) -> usize {
    internal_field_out_of_bounds(i0 as i32);
    0
}

pub unsafe fn handle_scope_operator_new_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::operator_new(i0 as usize);
    r as usize
}

pub unsafe fn handle_scope_operator_new_array_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::operator_new_array(i0 as usize);
    r as usize
}

pub unsafe fn handle_scope_operator_delete_for_cxx(i0: usize, i1: usize) -> usize {
    v8_local_handle::HandleScope::operator_delete(i0 as *mut rt::c_void, i1 as usize);
    0
}

pub unsafe fn handle_scope_operator_delete_array_for_cxx(i0: usize, i1: usize) -> usize {
    v8_local_handle::HandleScope::operator_delete_array(i0 as *mut rt::c_void, i1 as usize);
    0
}

pub unsafe fn handle_scope_number_of_handles_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::number_of_handles(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn handle_scope_extend_for_cxx(i0: usize) -> usize {
    let r = v8_local_handle::HandleScope::extend(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn handle_scope_delete_extensions_for_cxx(i0: usize, i1: usize) -> usize {
    v8_local_handle::HandleScope::delete_extensions(
        i0 as *mut v8_local_handle::HandleScope,
        i1 as *mut v8_isolate::Isolate,
    );
    0
}

pub unsafe fn escapable_handle_scope_base_construct_for_cxx(i0: usize, i1: usize) -> usize {
    EscapableHandleScopeBase::construct(i0 as *mut EscapableHandleScopeBase, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn escapable_handle_scope_base_escape_slot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = EscapableHandleScopeBase::escape_slot(i0 as *mut EscapableHandleScopeBase, i1 as *mut usize);
    r as usize
}

pub unsafe fn seal_handle_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    SealHandleScope::construct(i0 as *mut SealHandleScope, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn seal_handle_scope_destroy_for_cxx(i0: usize) -> usize {
    SealHandleScope::destroy(i0 as *mut SealHandleScope);
    0
}

pub unsafe fn data_is_module_for_cxx(i0: usize) -> usize {
    let r = Data::is_module(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_module_request_for_cxx(i0: usize) -> usize {
    let r = Data::is_module_request(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_fixed_array_for_cxx(i0: usize) -> usize {
    let r = Data::is_fixed_array(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_value_for_cxx(i0: usize) -> usize {
    let r = Data::is_value(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_private_for_cxx(i0: usize) -> usize {
    let r = Data::is_private(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_object_template_for_cxx(i0: usize) -> usize {
    let r = Data::is_object_template(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_function_template_for_cxx(i0: usize) -> usize {
    let r = Data::is_function_template(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_dictionary_template_for_cxx(i0: usize) -> usize {
    let r = Data::is_dictionary_template(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_context_for_cxx(i0: usize) -> usize {
    let r = Data::is_context(i0 as *const Data);
    r as usize
}

pub unsafe fn data_is_cpp_heap_external_for_cxx(i0: usize) -> usize {
    let r = Data::is_cpp_heap_external(i0 as *const Data);
    r as usize
}

pub unsafe fn context_enter_for_cxx(i0: usize) -> usize {
    Context::enter(i0 as *mut Context);
    0
}

pub unsafe fn context_exit_for_cxx(i0: usize) -> usize {
    Context::exit(i0 as *mut Context);
    0
}

pub unsafe fn backup_incumbent_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    BackupIncumbentScope::construct(i0 as *mut BackupIncumbentScope, rt::from_c_words::<Local<Context>, 1>([i1]));
    0
}

pub unsafe fn backup_incumbent_scope_destroy_for_cxx(i0: usize) -> usize {
    BackupIncumbentScope::destroy(i0 as *mut BackupIncumbentScope);
    0
}

pub unsafe fn context_get_number_of_embedder_data_fields_for_cxx(i0: usize) -> usize {
    let r = Context::get_number_of_embedder_data_fields(i0 as *mut Context);
    r as usize
}

pub unsafe fn context_slow_get_embedder_data_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::slow_get_embedder_data(i0 as *mut Context, i1 as i32);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn context_set_embedder_data_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Context::set_embedder_data(i0 as *mut Context, i1 as i32, rt::from_c_words::<Local<Value>, 1>([i2]));
    0
}

pub unsafe fn context_slow_get_embedder_data_v2_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::slow_get_embedder_data_v2(i0 as *mut Context, i1 as i32);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn context_set_embedder_data_v2_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Context::set_embedder_data_v2(i0 as *mut Context, i1 as i32, rt::from_c_words::<Local<Data>, 1>([i2]));
    0
}

pub unsafe fn context_set_embedder_data_v3_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Context::set_embedder_data_v3(i0 as *mut Context, i1 as i32, rt::from_c_words::<Local<Data>, 1>([i2]));
    0
}

pub unsafe fn context_get_aligned_pointer_from_embedder_data_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Context::get_aligned_pointer_from_embedder_data(i0 as *mut Context, i1 as i32, i2 as u16);
    r as usize
}

pub unsafe fn context_slow_get_aligned_pointer_from_embedder_data_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r =
        Context::slow_get_aligned_pointer_from_embedder_data(i0 as *mut Context, i1 as i32, i2 as CppHeapPointerTag);
    r as usize
}

pub unsafe fn context_set_aligned_pointer_in_embedder_data_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    Context::set_aligned_pointer_in_embedder_data_void(i0 as *mut Context, i1 as i32, i2 as *mut rt::c_void, i3 as u16);
    0
}

pub unsafe fn context_set_aligned_pointer_in_embedder_data_v2_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    Context::set_aligned_pointer_in_embedder_data_v2_void(
        i0 as *mut Context,
        i1 as i32,
        i2 as *mut rt::c_void,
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
        i0 as *mut Context,
        i1 as i32,
        i2 as *mut rt::c_void,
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
        i0 as *mut Context,
        i1 as i32,
        i2 as *mut rt::c_void,
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn template_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    Template::set(
        i0 as *mut Template,
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        i3 as PropertyAttribute,
    );
    0
}

pub unsafe fn template_set_private_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    Template::set_private(
        i0 as *mut Template,
        rt::from_c_words::<Local<Private>, 1>([i1]),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        i3 as PropertyAttribute,
    );
    0
}

pub unsafe fn template_set_accessor_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    Template::set_accessor_property(
        i0 as *mut Template,
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i2]),
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i3]),
        i4 as PropertyAttribute,
    );
    0
}

pub unsafe fn function_template_prototype_template_for_cxx(i0: usize) -> usize {
    let r = FunctionTemplate::prototype_template(i0 as *mut FunctionTemplate);
    let w_r = rt::c_words::<Local<ObjectTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_set_prototype_provider_template_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_prototype_provider_template(
        i0 as *mut FunctionTemplate,
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_new(
    i_isolate: *mut Isolate,
    callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    data: Local<Data>,
    signature: Local<Signature>,
    length: i32,
    behavior: ConstructorBehavior,
    do_not_cache: bool,
    cached_property_name: Local<Private>,
    side_effect_type: SideEffectType,
    c_function_overloads: *const span<CFunction, *const CFunction>,
) -> DirectHandle<FunctionTemplateInfo> {
    let obj = Factory::new_function_template_info(Isolate::factory(i_isolate), length, do_not_cache);
    // Disallow GC until all fields of obj have acceptable types.
    let raw = obj.deref();
    if !signature.base.base.is_empty() {
        FunctionTemplateInfo::set_signature(
            raw.arrow(),
            <TaggedUnion<Union<FunctionTemplateInfo, Undefined>>>::from_tagged::<FunctionTemplateInfo>(
                Utils::open_direct_handle_signature(Local::<Signature>::deref(&raw const signature)).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if !cached_property_name.base.base.is_empty() {
        FunctionTemplateInfo::set_cached_property_name(
            raw.arrow(),
            Utils::open_direct_handle_data(Local::<Private>::deref(&raw const cached_property_name) as *const Data)
                .deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if matches!(behavior, ConstructorBehavior::Throw) {
        FunctionTemplateInfo::set_remove_prototype(raw.arrow(), true);
    }
    if callback.is_some() {
        FunctionTemplate::set_call_handler(
            Local::<FunctionTemplate>::arrow(&Utils::to_local_function_template_info(obj)),
            callback,
            data,
            side_effect_type,
            c_function_overloads,
        );
    }
    obj
}

pub unsafe fn function_template_inherit_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::inherit(i0 as *mut FunctionTemplate, rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]));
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
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        rt::from_c_words::<Local<Signature>, 1>([i3]),
        i4 as i32,
        ConstructorBehavior::from_raw(i5 as i32),
        SideEffectType::from_raw(s0 as i32),
        s1 as *const CFunction,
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
        v8_isolate: *mut v8_isolate::Isolate,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
        c_function: *const CFunction,
        instance_type: u16,
        allowed_receiver_instance_type_range_start: u16,
        allowed_receiver_instance_type_range_end: u16,
    ) -> Local<Self> {
        let i_isolate = v8_isolate as *mut Isolate;
        // Changes to the environment cannot be captured in the snapshot. Expect no
        // function templates when the isolate is created for serialization.
        if !Utils::api_check(
            c_function.is_null() || matches!(behavior, ConstructorBehavior::Throw),
            c"FunctionTemplate::New".as_ptr(),
            c"Fast API calls are not supported for constructor functions".as_ptr(),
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
            Local::<Private>::new(),
            side_effect_type,
            &if !c_function.is_null() {
                span::<CFunction, *const CFunction>::with_first(c_function, 1)
            } else {
                span::<CFunction, *const CFunction>::new()
            },
        );
        if instance_type != 0 {
            if !Utils::api_check(
                is_in_range(
                    instance_type as i32,
                    Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE,
                    Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE,
                ),
                c"FunctionTemplate::New".as_ptr(),
                c"instance_type is outside the range of valid JSApiObject types".as_ptr(),
            ) {
                return Local::new();
            }
            FunctionTemplateInfo::set_instance_type(templ.arrow().arrow().arrow(), instance_type as i32);
        }
        if allowed_receiver_instance_type_range_start != 0 || allowed_receiver_instance_type_range_end != 0 {
            if !Utils::api_check(
                Internals::FIRST_EMBEDDER_JS_API_OBJECT_TYPE <= allowed_receiver_instance_type_range_start as i32
                    && allowed_receiver_instance_type_range_start <= allowed_receiver_instance_type_range_end
                    && allowed_receiver_instance_type_range_end as i32 <= Internals::LAST_EMBEDDER_JS_API_OBJECT_TYPE,
                c"FunctionTemplate::New".as_ptr(),
                c"allowed receiver instance type range is outside the range of valid JSApiObject types".as_ptr(),
            ) {
                return Local::new();
            }
            FunctionTemplateInfo::set_allowed_receiver_instance_type_range(
                templ.arrow().arrow().arrow(),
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
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        rt::from_c_words::<Local<Signature>, 1>([i3]),
        i4 as i32,
        ConstructorBehavior::from_raw(i5 as i32),
        SideEffectType::from_raw(s0 as i32),
        s1 as *const span<CFunction, *const CFunction>,
    );
    let w_r = rt::c_words::<Local<FunctionTemplate>, 1>(r);
    w_r[0]
}

impl FunctionTemplate {
    /// Creates a function template for multiple overloaded fast API calls.
    pub unsafe fn new_with_c_function_overloads(
        v8_isolate: *mut v8_isolate::Isolate,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        behavior: ConstructorBehavior,
        side_effect_type: SideEffectType,
        c_function_overloads: *const span<CFunction, *const CFunction>,
    ) -> Local<Self> {
        let i_isolate = v8_isolate as *mut Isolate;
        // Check that all overloads of the fast API callback have different numbers of
        // parameters. Since the number of overloads is supposed to be small, just
        // comparing them with each other should be fine.
        for i in 0..(*c_function_overloads).size() {
            for j in i + 1..(*c_function_overloads).size() {
                check_ne_4!(
                    (*(*c_function_overloads).data().add(i)).argument_count(),
                    (*(*c_function_overloads).data().add(j)).argument_count(),
                    c"c_function_overloads.data()[i].ArgumentCount() != c_function_overloads.data()[j].ArgumentCount()"
                );
            }
        }
        if !Utils::api_check(
            (*c_function_overloads).empty() || matches!(behavior, ConstructorBehavior::Throw),
            c"FunctionTemplate::NewWithCFunctionOverloads".as_ptr(),
            c"Fast API calls are not supported for constructor functions".as_ptr(),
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
            Local::<Private>::new(),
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
        i0 as *mut v8_isolate::Isolate,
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
        v8_isolate: *mut v8_isolate::Isolate,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        cache_property: Local<Private>,
        data: Local<Data>,
        signature: Local<Signature>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> Local<Self> {
        let i_isolate = v8_isolate as *mut Isolate;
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
            &span::<CFunction, *const CFunction>::new(),
        );
        Utils::to_local_function_template_info(templ)
    }
}

pub unsafe fn signature_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Signature::make(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]));
    let w_r = rt::c_words::<Local<Signature>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_set_call_handler_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    FunctionTemplate::set_call_handler(
        i0 as *mut FunctionTemplate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
        SideEffectType::from_raw(i3 as i32),
        i4 as *const span<CFunction, *const CFunction>,
    );
    0
}

impl FunctionTemplate {
    /// Set the call-handler callback for a FunctionTemplate.  This
    /// callback is called whenever the function created from this
    /// FunctionTemplate is called. The 'c_function' represents a fast
    /// API call, see the comment above the class declaration.
    pub unsafe fn set_call_handler(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        mut data: Local<Data>,
        side_effect_type: SideEffectType,
        c_function_overloads: *const span<CFunction, *const CFunction>,
    ) {
        let info = Utils::open_direct_handle_function_template(this);
        ensure_not_published(info, c"v8::FunctionTemplate::SetCallHandler".as_ptr());
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        FunctionTemplateInfo::set_has_side_effects(
            info.arrow().arrow().arrow(),
            !matches!(side_effect_type, SideEffectType::HasNoSideEffect),
        );
        FunctionTemplateInfo::set_callback(
            info.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(callback),
        );
        if data.base.base.is_empty() {
            data = Local::<Data>::from_local_primitive(undefined(i_isolate as *mut v8_isolate::Isolate));
        }
        // "Release" callback and callback data fields.
        FunctionTemplateInfo::set_callback_data(
            info.arrow().arrow().arrow(),
            Utils::open_direct_handle_data(Local::<Data>::deref(&raw const data)).deref_object(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !(*c_function_overloads).empty() {
            let function_count = (*c_function_overloads).size() as u32;
            let function_overloads = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                function_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            for i in 0..function_count {
                let c_function = (*c_function_overloads).data().offset(i as isize);
                let overload = DirectHandle::<Foreign>::from_handle(Factory::new_foreign::<{ C_FUNCTION_TAG }>(
                    Isolate::factory(i_isolate),
                    c_function as usize,
                    AllocationType::Young,
                ));
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    function_overloads.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    TaggedObject::from_tagged_impl(overload.deref().base.base),
                    DEFAULT_MODE,
                );
            }
            FunctionTemplateInfo::set_c_function_overloads(i_isolate, info, function_overloads);
        }
    }
}

pub unsafe fn make_accessor_info(
    i_isolate: *mut Isolate,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
    mut setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
    data: Local<Data>,
    replace_on_access: bool,
) -> DirectHandle<AccessorInfo> {
    let obj = Factory::new_accessor_info(Isolate::factory(i_isolate));
    AccessorInfo::set_getter(
        obj.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(i_isolate),
        rt::fn_address(getter),
    );
    if setter.is_none() {
        setter = Some(Accessors::reconfigure_to_data_property_c);
    }
    AccessorInfo::set_setter(
        obj.arrow().arrow().arrow(),
        IsolateForSandbox::new::<Isolate>(i_isolate),
        rt::fn_address(setter),
    );
    let mut accessor_name = Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const name));
    if !is_unique_name_name(accessor_name.deref()) {
        accessor_name = DirectHandle::<Name>::from_direct_handle(Factory::internalize_string_direct_handle_string(
            Isolate::factory(i_isolate),
            cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(accessor_name),
        ));
    }
    let raw_obj = obj.deref();
    if data.base.base.is_empty() {
        AccessorInfo::set_data(
            raw_obj.arrow(),
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    } else {
        AccessorInfo::set_data(
            raw_obj.arrow(),
            Utils::open_direct_handle_data(Local::<Data>::deref(&raw const data)).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    AccessorInfo::set_name(raw_obj.arrow(), accessor_name.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    AccessorInfo::set_replace_on_access(raw_obj.arrow(), replace_on_access);
    AccessorInfo::set_initial_property_attributes(raw_obj.arrow(), NONE);
    obj
}

pub unsafe fn function_template_instance_template_for_cxx(i0: usize) -> usize {
    let r = FunctionTemplate::instance_template(i0 as *mut FunctionTemplate);
    let w_r = rt::c_words::<Local<ObjectTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_set_length_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_length(i0 as *mut FunctionTemplate, i1 as i32);
    0
}

pub unsafe fn function_template_set_class_name_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_class_name(
        i0 as *mut FunctionTemplate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_set_interface_name_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_interface_name(
        i0 as *mut FunctionTemplate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn function_template_set_exception_context_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_exception_context(i0 as *mut FunctionTemplate, ExceptionContext::from_raw(i1 as u32));
    0
}

pub unsafe fn function_template_set_accept_any_receiver_for_cxx(i0: usize, i1: usize) -> usize {
    FunctionTemplate::set_accept_any_receiver(i0 as *mut FunctionTemplate, i1 as u8 != 0);
    0
}

pub unsafe fn function_template_read_only_prototype_for_cxx(i0: usize) -> usize {
    FunctionTemplate::read_only_prototype(i0 as *mut FunctionTemplate);
    0
}

pub unsafe fn function_template_remove_prototype_for_cxx(i0: usize) -> usize {
    FunctionTemplate::remove_prototype(i0 as *mut FunctionTemplate);
    0
}

pub unsafe fn object_template_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ObjectTemplate::make(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]));
    let w_r = rt::c_words::<Local<ObjectTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn template_set_accessor(
    template_obj: *mut Template,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
    setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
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
    AccessorInfo::set_initial_property_attributes(raw.arrow(), attribute);
    AccessorInfo::set_getter_side_effect_type(raw.arrow(), getter_side_effect_type);
    AccessorInfo::set_setter_side_effect_type(raw.arrow(), setter_side_effect_type);
    ApiNatives::add_native_data_property(i_isolate, info, accessor_info);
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
        i0 as *mut Template,
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
        i5 as PropertyAttribute,
        SideEffectType::from_raw(s0 as i32),
        SideEffectType::from_raw(s1 as i32),
    );
    0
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
        this: *mut Self,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
        setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
        data: Local<Data>,
        attribute: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) {
        template_set_accessor(
            this,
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
        i0 as *mut Template,
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>>(i2),
        rt::from_c_words::<Local<Data>, 1>([i3]),
        i4 as PropertyAttribute,
        SideEffectType::from_raw(i5 as i32),
        SideEffectType::from_raw(s0 as i32),
    );
    0
}

impl Template {
    /// Like set_native_data_property, but V8 will replace the native data property
    /// with a real data property on first access.
    pub unsafe fn set_lazy_data_property(
        this: *mut Self,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        attribute: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) {
        template_set_accessor(
            this,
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

pub unsafe fn template_set_intrinsic_data_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    Template::set_intrinsic_data_property(
        i0 as *mut Template,
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        Intrinsic::from_raw(i2 as u32),
        i3 as PropertyAttribute,
    );
    0
}

pub unsafe fn create_interceptor_info_indexed(
    i_isolate: *mut Isolate,
    getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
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
    let obj = Factory::new_interceptor_info(Isolate::factory(i_isolate), InterceptorKind::Indexed, AllocationType::Old);
    if getter.is_some() {
        InterceptorInfo::set_indexed_getter(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(getter),
        );
    }
    if setter.is_some() {
        InterceptorInfo::set_indexed_setter(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(setter),
        );
    }
    if query.is_some() {
        InterceptorInfo::set_indexed_query(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(query),
        );
    }
    if descriptor.is_some() {
        InterceptorInfo::set_indexed_descriptor(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(descriptor),
        );
    }
    if deleter.is_some() {
        InterceptorInfo::set_indexed_deleter(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(deleter),
        );
    }
    if enumerator.is_some() {
        InterceptorInfo::set_indexed_enumerator(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(enumerator),
        );
    }
    if definer.is_some() {
        InterceptorInfo::set_indexed_definer(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(definer),
        );
    }
    InterceptorInfo::set_can_intercept_symbols(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::ONLY_INTERCEPT_STRINGS).not(),
    );
    InterceptorInfo::set_non_masking(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::NON_MASKING).to_i32() != 0,
    );
    InterceptorInfo::set_has_no_side_effect(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::HAS_NO_SIDE_EFFECT).to_i32() != 0,
    );
    InterceptorInfo::set_has_dont_delete_property(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::HAS_DONT_DELETE_PROPERTY).to_i32() != 0,
    );
    if data.base.base.is_empty() {
        data = Local::<Data>::from_local_primitive(undefined(i_isolate as *mut v8_isolate::Isolate));
    }
    InterceptorInfo::set_data(
        obj.arrow().arrow().arrow(),
        Utils::open_direct_handle_data(Local::<Data>::deref(&raw const data)).deref_object(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    obj
}

pub unsafe fn create_interceptor_info_named(
    i_isolate: *mut Isolate,
    getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    deleter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<
        unsafe extern "C" fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
    >,
    mut data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    // TODO(saelo): instead of an in-sandbox struct with a lot of external
    // pointers (with different tags), consider creating an object in trusted
    // space instead. That way, only a single reference going out of the sandbox
    // would be required.
    let obj = Factory::new_interceptor_info(Isolate::factory(i_isolate), InterceptorKind::Named, AllocationType::Old);
    if getter.is_some() {
        InterceptorInfo::set_named_getter(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(getter),
        );
    }
    if setter.is_some() {
        InterceptorInfo::set_named_setter(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(setter),
        );
    }
    if query.is_some() {
        InterceptorInfo::set_named_query(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(query),
        );
    }
    if descriptor.is_some() {
        InterceptorInfo::set_named_descriptor(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(descriptor),
        );
    }
    if deleter.is_some() {
        InterceptorInfo::set_named_deleter(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(deleter),
        );
    }
    if enumerator.is_some() {
        InterceptorInfo::set_named_enumerator(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(enumerator),
        );
    }
    if definer.is_some() {
        InterceptorInfo::set_named_definer(
            obj.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
            rt::fn_address(definer),
        );
    }
    InterceptorInfo::set_can_intercept_symbols(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::ONLY_INTERCEPT_STRINGS).not(),
    );
    InterceptorInfo::set_non_masking(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::NON_MASKING).to_i32() != 0,
    );
    InterceptorInfo::set_has_no_side_effect(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::HAS_NO_SIDE_EFFECT).to_i32() != 0,
    );
    InterceptorInfo::set_has_dont_delete_property(
        obj.arrow().arrow().arrow(),
        bitand_4::<PropertyHandlerFlags, i32>(flags, property_handler_flags::HAS_DONT_DELETE_PROPERTY).to_i32() != 0,
    );
    if data.base.base.is_empty() {
        data = Local::<Data>::from_local_primitive(undefined(i_isolate as *mut v8_isolate::Isolate));
    }
    InterceptorInfo::set_data(
        obj.arrow().arrow().arrow(),
        Utils::open_direct_handle_data(Local::<Data>::deref(&raw const data)).deref_object(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    obj
}

pub unsafe fn create_named_interceptor_info(
    i_isolate: *mut Isolate,
    getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<
        unsafe extern "C" fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
    >,
    data: Local<Data>,
    flags: Flags<i32, i32, i32>,
) -> DirectHandle<InterceptorInfo> {
    let interceptor = create_interceptor_info_named(
        i_isolate, getter, setter, query, descriptor, remover, enumerator, definer, data, flags,
    );
    interceptor
}

pub unsafe fn create_indexed_interceptor_info(
    i_isolate: *mut Isolate,
    getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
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
    templ: *mut ObjectTemplate,
    getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    descriptor: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    remover: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    definer: Option<
        unsafe extern "C" fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
    >,
    data: Local<Data>,
    flags: PropertyHandlerFlags,
) {
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let cons = ensure_constructor(i_isolate, templ);
    ensure_not_published(cons, c"ObjectTemplateSetNamedPropertyHandler".as_ptr());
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
        Flags::<i32, i32, i32>::from_flag(flags),
    );
    FunctionTemplateInfo::set_named_property_handler(
        i_isolate,
        cons,
        DirectHandle::<Union<Undefined, InterceptorInfo>>::from_direct_handle_interceptor_info(obj),
    );
}

pub unsafe fn object_template_set_handler_for_cxx(i0: usize, i1: usize) -> usize {
    ObjectTemplate::set_handler(i0 as *mut ObjectTemplate, i1 as *const NamedPropertyHandlerConfiguration);
    0
}

pub unsafe fn object_template_mark_as_undetectable_for_cxx(i0: usize) -> usize {
    ObjectTemplate::mark_as_undetectable(i0 as *mut ObjectTemplate);
    0
}

pub unsafe fn object_template_set_access_check_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ObjectTemplate::set_access_check_callback(
        i0 as *mut ObjectTemplate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize) -> bool>>(i1),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize) -> bool>,
        mut data: Local<Value>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, this);
        ensure_not_published(cons, c"v8::ObjectTemplate::SetAccessCheckCallback".as_ptr());
        let info = Factory::new_access_check_info(Isolate::factory(i_isolate));
        let foreign = from_c_data_api_access_check_callback_tag(i_isolate, callback);
        AccessCheckInfo::set_callback(
            info.arrow().arrow().arrow(),
            TaggedUnionForeign::from_tagged_union::<Union<Smi, Foreign>>(foreign.deref_2()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if data.base.base.is_empty() {
            data = Local::<Value>::from_local_primitive(undefined(i_isolate as *mut v8_isolate::Isolate));
        }
        AccessCheckInfo::set_data(
            info.arrow().arrow().arrow(),
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const data) as *const Data).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_access_check_info(
            i_isolate,
            cons,
            DirectHandle::<Union<Undefined, AccessCheckInfo>>::from_direct_handle_access_check_info(info),
        );
        FunctionTemplateInfo::set_needs_access_check(cons.arrow().arrow().arrow(), true);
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
        i0 as *mut ObjectTemplate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize) -> bool>>(i1),
        i2 as *const NamedPropertyHandlerConfiguration,
        i3 as *const IndexedPropertyHandlerConfiguration,
        rt::from_c_words::<Local<Value>, 1>([i4]),
    );
    0
}

impl ObjectTemplate {
    /// Like set_access_check_callback but invokes an interceptor on failed access
    /// checks instead of looking up all-can-read properties. You can only use
    /// either this method or set_access_check_callback, but not both at the same
    /// time.
    pub unsafe fn set_access_check_callback_and_handler(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize) -> bool>,
        named_handler: *const NamedPropertyHandlerConfiguration,
        indexed_handler: *const IndexedPropertyHandlerConfiguration,
        mut data: Local<Value>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, this);
        ensure_not_published(cons, c"v8::ObjectTemplate::SetAccessCheckCallbackWithHandler".as_ptr());
        let info = Factory::new_access_check_info(Isolate::factory(i_isolate));
        let foreign = from_c_data_api_access_check_callback_tag(i_isolate, callback);
        AccessCheckInfo::set_callback(
            info.arrow().arrow().arrow(),
            TaggedUnionForeign::from_tagged_union::<Union<Smi, Foreign>>(foreign.deref_2()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let named_interceptor = create_named_interceptor_info(
            i_isolate,
            (*named_handler).getter,
            (*named_handler).setter,
            (*named_handler).query,
            (*named_handler).descriptor,
            (*named_handler).deleter,
            (*named_handler).enumerator,
            (*named_handler).definer,
            (*named_handler).data,
            Flags::<i32, i32, i32>::from_flag((*named_handler).flags),
        );
        AccessCheckInfo::set_named_interceptor(
            info.arrow().arrow().arrow(),
            TaggedUnionInterceptorInfo::from_tagged::<InterceptorInfo>(named_interceptor.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let indexed_interceptor = create_indexed_interceptor_info(
            i_isolate,
            (*indexed_handler).getter,
            (*indexed_handler).setter,
            (*indexed_handler).query,
            (*indexed_handler).descriptor,
            (*indexed_handler).deleter,
            (*indexed_handler).enumerator,
            (*indexed_handler).definer,
            (*indexed_handler).data,
            Flags::<i32, i32, i32>::from_flag((*indexed_handler).flags),
        );
        if (*indexed_handler).index_of.is_some() {
            InterceptorInfo::set_indexed_index_of(
                indexed_interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(i_isolate),
                rt::fn_address((*indexed_handler).index_of),
            );
        }
        if (*indexed_handler).iterable_to_list.is_some() {
            InterceptorInfo::set_indexed_iterable_to_list(
                indexed_interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(i_isolate),
                rt::fn_address((*indexed_handler).iterable_to_list),
            );
        }
        AccessCheckInfo::set_indexed_interceptor(
            info.arrow().arrow().arrow(),
            TaggedUnionInterceptorInfo::from_tagged::<InterceptorInfo>(indexed_interceptor.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if data.base.base.is_empty() {
            data = Local::<Value>::from_local_primitive(undefined(i_isolate as *mut v8_isolate::Isolate));
        }
        AccessCheckInfo::set_data(
            info.arrow().arrow().arrow(),
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const data) as *const Data).deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_access_check_info(
            i_isolate,
            cons,
            DirectHandle::<Union<Undefined, AccessCheckInfo>>::from_direct_handle_access_check_info(info),
        );
        FunctionTemplateInfo::set_needs_access_check(cons.arrow().arrow().arrow(), true);
    }
}

pub unsafe fn object_template_set_handler_for_cxx_indexed_property_handler_configuration(
    i0: usize,
    i1: usize,
) -> usize {
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        i0 as *mut ObjectTemplate,
        i1 as *const IndexedPropertyHandlerConfiguration,
    );
    0
}

pub unsafe fn object_template_set_call_as_function_handler_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ObjectTemplate::set_call_as_function_handler(
        i0 as *mut ObjectTemplate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    0
}

impl ObjectTemplate {
    /// Sets the callback to be used when calling instances created from
    /// this template as a function.  If no callback is set, instances
    /// behave like normal JavaScript objects that cannot be called as a
    /// function.
    pub unsafe fn set_call_as_function_handler(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        data: Local<Data>,
    ) {
        let i_isolate = Isolate::Current();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let cons = ensure_constructor(i_isolate, this);
        ensure_not_published(cons, c"v8::ObjectTemplate::SetCallAsFunctionHandler".as_ptr());
        // This template is just a container for callback and data values and thus
        // it's not supposed to be instantiated. Don't cache it.
        let do_not_cache = true;
        let length: i32 = 0;
        let templ = Factory::new_function_template_info(Isolate::factory(i_isolate), length, do_not_cache);
        FunctionTemplateInfo::set_is_object_template_call_handler(templ.arrow().arrow().arrow(), true);
        FunctionTemplate::set_call_handler(
            Local::<FunctionTemplate>::arrow(&Utils::to_local_function_template_info(templ)),
            callback,
            data,
            SideEffectType::HasSideEffect,
            &span::<CFunction, *const CFunction>::new(),
        );
        FunctionTemplateInfo::set_instance_call_handler(
            i_isolate,
            cons,
            DirectHandle::<Union<Undefined, FunctionTemplateInfo>>::from_direct_handle_function_template_info(templ),
        );
    }
}

pub unsafe fn object_template_internal_field_count_for_cxx(i0: usize) -> usize {
    let r = ObjectTemplate::internal_field_count(i0 as *const ObjectTemplate);
    r as usize
}

pub unsafe fn object_template_set_internal_field_count_for_cxx(i0: usize, i1: usize) -> usize {
    ObjectTemplate::set_internal_field_count(i0 as *mut ObjectTemplate, i1 as i32);
    0
}

pub unsafe fn object_template_is_immutable_proto_for_cxx(i0: usize) -> usize {
    let r = ObjectTemplate::is_immutable_proto(i0 as *const ObjectTemplate);
    r as usize
}

pub unsafe fn object_template_set_immutable_proto_for_cxx(i0: usize) -> usize {
    ObjectTemplate::set_immutable_proto(i0 as *mut ObjectTemplate);
    0
}

pub unsafe fn object_template_is_code_like_for_cxx(i0: usize) -> usize {
    let r = ObjectTemplate::is_code_like(i0 as *const ObjectTemplate);
    r as usize
}

pub unsafe fn object_template_set_code_like_for_cxx(i0: usize) -> usize {
    ObjectTemplate::set_code_like(i0 as *mut ObjectTemplate);
    0
}

pub unsafe fn dictionary_template_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = DictionaryTemplate::make(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<span<string_view, *const string_view>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<Local<DictionaryTemplate>, 1>(r);
    w_r[0]
}

pub unsafe fn dictionary_template_new_instance_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = DictionaryTemplate::new_instance(
        i0 as *mut DictionaryTemplate,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<span<MaybeLocal<Value>>, 2>([i2, i3]),
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn cached_data_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    CachedData::construct(i0 as *mut CachedData, i1 as *const u8, i2 as i32, BufferPolicy::from_raw(i3 as u32));
    0
}

pub unsafe fn cached_data_destroy_for_cxx(i0: usize) -> usize {
    CachedData::destroy(i0 as *mut CachedData);
    0
}

pub unsafe fn cached_data_compatibility_check_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CachedData::compatibility_check(i0 as *mut CachedData, i1 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<CompatibilityCheckResult, 1>(r);
    w_r[0]
}

pub unsafe fn streamed_source_construct_for_cxx_external_source_stream(i0: usize, i1: usize, i2: usize) -> usize {
    StreamedSource::construct_external_source_stream(
        i0 as *mut StreamedSource,
        rt::from_c_words::<unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>>, 1>([i1]),
        StreamedSourceEncoding::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn streamed_source_construct_for_cxx(i0: usize, i1: usize) -> usize {
    StreamedSource::construct(
        i0 as *mut StreamedSource,
        rt::from_c_words::<unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>, 1>(
            [i1],
        ),
    );
    0
}

pub unsafe fn streamed_source_destroy_for_cxx(i0: usize) -> usize {
    StreamedSource::destroy(i0 as *mut StreamedSource);
    0
}

pub unsafe fn unbound_script_bind_to_current_context_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::bind_to_current_context(i0 as *mut UnboundScript);
    let w_r = rt::c_words::<Local<v8_script::Script>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_script_get_id_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_id(i0 as *const UnboundScript);
    r as usize
}

pub unsafe fn unbound_script_script_id_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::script_id(i0 as *const UnboundScript);
    r as usize
}

pub unsafe fn unbound_script_get_line_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = UnboundScript::get_line_number(i0 as *mut UnboundScript, i1 as i32);
    r as usize
}

pub unsafe fn unbound_script_get_column_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = UnboundScript::get_column_number(i0 as *mut UnboundScript, i1 as i32);
    r as usize
}

pub unsafe fn unbound_script_get_script_name_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_script_name(i0 as *mut UnboundScript);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_script_get_source_url_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_source_url(i0 as *mut UnboundScript);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_script_get_source_mapping_url_for_cxx(i0: usize) -> usize {
    let r = UnboundScript::get_source_mapping_url(i0 as *mut UnboundScript);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_module_script_get_source_url_for_cxx(i0: usize) -> usize {
    let r = UnboundModuleScript::get_source_url(i0 as *mut UnboundModuleScript);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn unbound_module_script_script_id_for_cxx(i0: usize) -> usize {
    let r = UnboundModuleScript::script_id(i0 as *const UnboundModuleScript);
    r as usize
}

pub unsafe fn unbound_module_script_get_source_mapping_url_for_cxx(i0: usize) -> usize {
    let r = UnboundModuleScript::get_source_mapping_url(i0 as *mut UnboundModuleScript);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_run_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Script::run(i0 as *mut v8_script::Script, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_run_for_cxx_with_host_defined_options(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_script::Script::run_with_host_defined_options(
        i0 as *mut v8_script::Script,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Data>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_or_module_get_resource_name_for_cxx(i0: usize) -> usize {
    let r = ScriptOrModule::get_resource_name(i0 as *mut ScriptOrModule);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_or_module_host_defined_options_for_cxx(i0: usize) -> usize {
    let r = ScriptOrModule::host_defined_options(i0 as *mut ScriptOrModule);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn script_get_unbound_script_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::get_unbound_script(i0 as *mut v8_script::Script);
    let w_r = rt::c_words::<Local<UnboundScript>, 1>(r);
    w_r[0]
}

pub unsafe fn script_script_id_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::script_id(i0 as *const v8_script::Script);
    r as usize
}

pub unsafe fn script_get_resource_name_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::get_resource_name(i0 as *mut v8_script::Script);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn script_get_produced_compile_hints_for_cxx(i0: usize, i1: usize) -> usize {
    v8_script::Script::get_produced_compile_hints(
        i0 as *mut vector<i32, allocator<i32>>,
        i1 as *const v8_script::Script,
    );
    i0
}

pub unsafe fn script_get_compile_hints_collector_for_cxx(i0: usize) -> usize {
    let r = v8_script::Script::get_compile_hints_collector(i0 as *const v8_script::Script);
    let w_r = rt::c_words::<Local<CompileHintsCollector>, 1>(r);
    w_r[0]
}

pub unsafe fn compile_hints_collector_get_compile_hints_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    CompileHintsCollector::get_compile_hints(
        i0 as *mut vector<i32, allocator<i32>>,
        i1 as *const CompileHintsCollector,
        i2 as *mut v8_isolate::Isolate,
    );
    i0
}

pub unsafe fn primitive_array_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = PrimitiveArray::make(i0 as *mut v8_isolate::Isolate, i1 as i32);
    let w_r = rt::c_words::<Local<PrimitiveArray>, 1>(r);
    w_r[0]
}

pub unsafe fn primitive_array_length_for_cxx(i0: usize) -> usize {
    let r = PrimitiveArray::length(i0 as *const PrimitiveArray);
    r as usize
}

pub unsafe fn primitive_array_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    PrimitiveArray::set(
        i0 as *mut PrimitiveArray,
        i1 as *mut v8_isolate::Isolate,
        i2 as i32,
        rt::from_c_words::<Local<Primitive>, 1>([i3]),
    );
    0
}

pub unsafe fn primitive_array_get_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = PrimitiveArray::get(i0 as *mut PrimitiveArray, i1 as *mut v8_isolate::Isolate, i2 as i32);
    let w_r = rt::c_words::<Local<Primitive>, 1>(r);
    w_r[0]
}

pub unsafe fn primitive_array_check_cast_for_cxx(i0: usize) -> usize {
    PrimitiveArray::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn fixed_array_length_for_cxx(i0: usize) -> usize {
    let r = v8_data::FixedArray::length(i0 as *const v8_data::FixedArray);
    r as usize
}

pub unsafe fn fixed_array_get_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_data::FixedArray::get(i0 as *const v8_data::FixedArray, i1 as i32);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn module_request_get_specifier_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_specifier(i0 as *const ModuleRequest);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn module_request_get_phase_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_phase(i0 as *const ModuleRequest);
    let w_r = rt::c_words::<ModuleImportPhase, 1>(r);
    w_r[0]
}

pub unsafe fn module_request_get_source_offset_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_source_offset(i0 as *const ModuleRequest);
    r as usize
}

pub unsafe fn module_request_get_import_attributes_for_cxx(i0: usize) -> usize {
    let r = ModuleRequest::get_import_attributes(i0 as *const ModuleRequest);
    let w_r = rt::c_words::<Local<v8_data::FixedArray>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_resource_name_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_resource_name(i0 as *const v8_script::Module);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_status_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_status(i0 as *const v8_script::Module);
    let w_r = rt::c_words::<ModuleStatus, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_exception_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_exception(i0 as *const v8_script::Module);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_module_requests_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_module_requests(i0 as *const v8_script::Module);
    let w_r = rt::c_words::<Local<v8_data::FixedArray>, 1>(r);
    w_r[0]
}

pub unsafe fn module_source_offset_to_location_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::source_offset_to_location(i0 as *const v8_script::Module, i1 as i32);
    let w_r = rt::c_words::<Location, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_module_namespace_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_script::Module::get_module_namespace(i0 as *mut v8_script::Module, ModuleImportPhase::from_raw(i1 as i32));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_unbound_module_script_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_unbound_module_script(i0 as *mut v8_script::Module);
    let w_r = rt::c_words::<Local<UnboundModuleScript>, 1>(r);
    w_r[0]
}

pub unsafe fn module_script_id_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::script_id(i0 as *const v8_script::Module);
    r as usize
}

pub unsafe fn module_has_top_level_await_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::has_top_level_await(i0 as *const v8_script::Module);
    r as usize
}

pub unsafe fn module_is_graph_async_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::is_graph_async(i0 as *const v8_script::Module);
    r as usize
}

pub unsafe fn module_is_source_text_module_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::is_source_text_module(i0 as *const v8_script::Module);
    r as usize
}

pub unsafe fn module_is_synthetic_module_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::is_synthetic_module(i0 as *const v8_script::Module);
    r as usize
}

pub unsafe fn module_get_identity_hash_for_cxx(i0: usize) -> usize {
    let r = v8_script::Module::get_identity_hash(i0 as *const v8_script::Module);
    r as usize
}

pub unsafe fn module_instantiate_module_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_script::Module::instantiate_module(
        i0 as *mut v8_script::Module,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize) -> usize>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize) -> usize>>(i3),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

impl v8_script::Module {
    /// Similar to the variant that takes resolve_module_callback and
    /// ResolveSourceCallback, but uses the index into the array that is returned
    /// by get_module_requests() instead of the specifier and import attributes to
    /// identify the requests.
    pub unsafe fn instantiate_module(
        this: *mut Self,
        context: Local<Context>,
        module_callback: Option<unsafe extern "C" fn(usize, usize, usize) -> usize>,
        source_callback: Option<unsafe extern "C" fn(usize, usize, usize) -> usize>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_InstantiateModule
            )
        );
        let mut callbacks = UserResolveCallbacks::new();
        callbacks.module_callback_by_index().write_unaligned(module_callback);
        callbacks.source_callback_by_index().write_unaligned(source_callback);
        if !Module::instantiate(i_isolate, Utils::open_handle_module(this), context, &raw const callbacks) {
            return Maybe::<bool>::new();
        }
        just::<bool>(true)
    }
}

pub unsafe fn module_instantiate_module_for_cxx_2(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_script::Module::instantiate_module_2(
        i0 as *mut v8_script::Module,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize, usize) -> usize>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize, usize) -> usize>>(i3),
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
        this: *mut Self,
        context: Local<Context>,
        module_callback: Option<unsafe extern "C" fn(usize, usize, usize, usize) -> usize>,
        source_callback: Option<unsafe extern "C" fn(usize, usize, usize, usize) -> usize>,
    ) -> Maybe<bool> {
        let i_isolate = Isolate::Current();
        rt::object!(
            api_scope = EnterV8Scope::<HandleScope>::construct(
                i_isolate,
                context,
                RuntimeCallCounterId::API_Module_InstantiateModule
            )
        );
        let mut callbacks = UserResolveCallbacks::new();
        callbacks.module_callback().write_unaligned(module_callback);
        callbacks.source_callback().write_unaligned(source_callback);
        if !Module::instantiate(i_isolate, Utils::open_handle_module(this), context, &raw const callbacks) {
            return Maybe::<bool>::new();
        }
        just::<bool>(true)
    }
}

pub unsafe fn module_evaluate_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::evaluate(i0 as *mut v8_script::Module, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn module_evaluate_for_import_defer_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_script::Module::evaluate_for_import_defer(
        i0 as *mut v8_script::Module,
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn module_create_synthetic_module_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_script::Module::create_synthetic_module(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as *const span<Local<v8_primitive::String>, *const Local<v8_primitive::String>>,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize) -> usize>>(i3),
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
        v8_isolate: *mut v8_isolate::Isolate,
        module_name: Local<v8_primitive::String>,
        export_names: *const span<Local<v8_primitive::String>, *const Local<v8_primitive::String>>,
        evaluation_steps: Option<unsafe extern "C" fn(usize, usize) -> usize>,
        host_defined_options: Local<Data>,
    ) -> Local<Self> {
        let i_isolate = v8_isolate as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let i_module_name =
            Utils::open_direct_handle_string(Local::<v8_primitive::String>::deref(&raw const module_name));
        let i_export_names = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            (*export_names).size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let i_export_names_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            i_export_names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..i_export_names_len {
            let str_ = Factory::internalize_string_direct_handle_string(
                Isolate::factory(i_isolate),
                Utils::open_direct_handle_string(Local::<v8_primitive::String>::deref(
                    (*export_names).index(i as usize),
                )),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                i_export_names.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(str_.deref().base.base),
                DEFAULT_MODE,
            );
        }
        let i_host_defined_options: DirectHandle<Object> = if host_defined_options.base.base.is_empty() {
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                i_isolate,
            )
                as *mut FactoryBase<Factory>))
        } else {
            Utils::open_direct_handle_data(Local::<Data>::deref(&raw const host_defined_options))
        };
        Utils::to_local_module(DirectHandle::<Module>::from_handle_synthetic_module(Factory::new_synthetic_module(
            Isolate::factory(i_isolate),
            i_module_name,
            i_export_names,
            evaluation_steps,
            i_host_defined_options,
        )))
    }
}

pub unsafe fn module_create_synthetic_module_for_cxx_2(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_script::Module::create_synthetic_module_2(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as *const span<Local<v8_primitive::String>, *const Local<v8_primitive::String>>,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize) -> usize>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
    );
    let w_r = rt::c_words::<Local<v8_script::Module>, 1>(r);
    w_r[0]
}

impl v8_script::Module {
    /// TODO(https://crbug.com/545375591): Advance to V8_DEPRECATED and then remove
    /// this overload once all embedders have been migrated to the one above.
    pub unsafe fn create_synthetic_module_2(
        v8_isolate: *mut v8_isolate::Isolate,
        module_name: Local<v8_primitive::String>,
        export_names: *const span<Local<v8_primitive::String>, *const Local<v8_primitive::String>>,
        evaluation_steps: Option<unsafe extern "C" fn(usize, usize) -> usize>,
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
    let r = v8_script::Module::get_synthetic_module_host_defined_options(i0 as *const v8_script::Module);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn module_set_synthetic_module_export_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_script::Module::set_synthetic_module_export(
        i0 as *mut v8_script::Module,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn module_get_stalled_top_level_await_messages_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_script::Module::get_stalled_top_level_await_messages(
        i0 as *mut pair<LocalVector<v8_script::Module>, LocalVector<Message>>,
        i1 as *mut v8_script::Module,
        i2 as *mut v8_isolate::Isolate,
    );
    i0
}

pub unsafe fn script_compiler_compile_unbound_internal_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_unbound_internal(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut ScriptCompilerSource,
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<UnboundScript>, 1>(r);
    w_r[0]
}

impl ScriptCompiler {
    pub unsafe fn compile_unbound_internal(
        v8_isolate: *mut v8_isolate::Isolate,
        source: *mut ScriptCompilerSource,
        options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
    ) -> MaybeLocal<UnboundScript> {
        let i_isolate = v8_isolate as *mut Isolate;
        rt::object!(
            api_scope = EnterV8NoScriptScope::<InternalEscapableScope>::construct(
                i_isolate,
                v8_isolate::Isolate::get_current_context(v8_isolate),
                RuntimeCallCounterId::API_ScriptCompiler_CompileUnbound
            )
        );
        let str_ = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&raw const (*source).source_string));
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2712.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.compile".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC2712.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileScript".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.CompileScript".as_ptr(),
                h,
            );
        }
        let script_details = get_script_details(
            i_isolate,
            (*source).resource_name,
            (*source).resource_line_offset,
            (*source).resource_column_offset,
            (*source).source_map_url,
            (*source).host_defined_options,
            (*source).resource_options,
        );
        let maybe_function_info: MaybeDirectHandle<SharedFunctionInfo>;
        if (options & Self::CONSUME_CODE_CACHE) as i32 != 0 {
            if (*source).consume_cache_task.to_bool() {
                // Take ownership of the internal deserialization task and clear it off
                // the consume task on the source.
                rt::scoped!(unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>, deserialize_task = unique_ptr::<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>::new_move(&raw mut (*(*source).consume_cache_task.arrow()).impl_));
                maybe_function_info = Compiler::get_shared_function_info_for_script_with_deserialize_task(
                    i_isolate,
                    str_,
                    &raw const script_details,
                    deserialize_task.get(),
                    options,
                    no_cache_reason,
                    NativesFlag::NOT_NATIVES_CODE,
                    &raw mut (*source).compilation_details,
                );
                (*(*source).cached_data.arrow()).rejected =
                    BackgroundDeserializeTask::rejected(deserialize_task.arrow());
            } else {
                // AlignedCachedData takes care of pointer-aligning the data.
                rt::scoped!(unique_ptr<AlignedCachedData, default_delete<AlignedCachedData>>, cached_data = make_unique_aligned_cached_data((*(*source).cached_data.arrow()).data, (*(*source).cached_data.arrow()).length));
                maybe_function_info = Compiler::get_shared_function_info_for_script_with_cached_data(
                    i_isolate,
                    str_,
                    &raw const script_details,
                    cached_data.get(),
                    options,
                    no_cache_reason,
                    NativesFlag::NOT_NATIVES_CODE,
                    &raw mut (*source).compilation_details,
                );
                (*(*source).cached_data.arrow()).rejected = AlignedCachedData::rejected(cached_data.arrow());
            }
        } else if (options & Self::CONSUME_COMPILE_HINTS) as i32 != 0 {
            maybe_function_info = Compiler::get_shared_function_info_for_script_with_compile_hints(
                i_isolate,
                str_,
                &raw const script_details,
                (*source).compile_hint_callback,
                (*source).compile_hint_callback_data,
                options,
                no_cache_reason,
                NativesFlag::NOT_NATIVES_CODE,
                &raw mut (*source).compilation_details,
            );
        } else {
            // Compile without any cache.
            maybe_function_info = Compiler::get_shared_function_info_for_script(
                i_isolate,
                str_,
                &raw const script_details,
                options,
                no_cache_reason,
                NativesFlag::NOT_NATIVES_CODE,
                &raw mut (*source).compilation_details,
            );
        }
        if !maybe_function_info.to_handle(&raw mut result) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(EnterV8InternalScope::<InternalEscapableScope, false>::escape::<UnboundScript>(
            api_scope as *mut EnterV8InternalScope<InternalEscapableScope, false>,
            to_api_handle::<UnboundScript>(DirectHandle::<Object>::from_direct_handle_shared_function_info(result)),
        ))
    }
}

pub unsafe fn script_compiler_compile_unbound_script_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_unbound_script(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut ScriptCompilerSource,
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<UnboundScript>, 1>(r);
    w_r[0]
}

pub unsafe fn script_compiler_compile_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as *mut ScriptCompilerSource,
        i2 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(i3 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Script>, 1>(r);
    w_r[0]
}

pub unsafe fn script_compiler_compile_module_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_module(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut ScriptCompilerSource,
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
        i1 as *mut ScriptCompilerSource,
        i2 as usize,
        i3 as *mut Local<v8_primitive::String>,
        i4 as usize,
        i5 as *mut Local<v8_object::Object>,
        s0 as ScriptCompilerCompileOptions,
        NoCacheReason::from_raw(s1 as u32),
    );
    let w_r = rt::c_words::<MaybeLocal<Function>, 1>(r);
    w_r[0]
}

pub unsafe fn script_streaming_task_run_for_cxx(i0: usize) -> usize {
    ScriptStreamingTask::run(i0 as *mut ScriptStreamingTask);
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
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut StreamedSource,
        v8_script::ScriptType::from_raw(i2 as i32),
        i3 as ScriptCompilerCompileOptions,
        rt::fn_from_word::<Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>>(i4),
        i5 as *mut rt::c_void,
    );
    r as usize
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
        v8_isolate: *mut v8_isolate::Isolate,
        source: *mut StreamedSource,
        type_: v8_script::ScriptType,
        options: ScriptCompilerCompileOptions,
        compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
    ) -> *mut ScriptStreamingTask {
        Utils::api_check(
            Self::compile_options_is_valid(options),
            c"v8::ScriptCompiler::StartStreaming".as_ptr(),
            c"Invalid CompileOptions".as_ptr(),
        );
        if !V8_FLAGS.script_streaming.to_bool() {
            return std::ptr::null_mut::<ScriptStreamingTask>();
        }
        let i_isolate = v8_isolate as *mut Isolate;
        let data = StreamedSource::impl_(source);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = make_unique_background_compile_task(data, i_isolate, type_, options, StreamedSource::compilation_details(source), compile_hint_callback, compile_hint_callback_data));
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::assign_move_unique_ptr(
            &raw mut (*data).task,
            &raw mut task,
        );
        rt::new_at(
            rt::operator_new(size_of::<ScriptStreamingTask>()) as *mut ScriptStreamingTask,
            ScriptStreamingTask::new(data),
        )
    }
}

pub unsafe fn consume_code_cache_task_construct_for_cxx(i0: usize, i1: usize) -> usize {
    ConsumeCodeCacheTask::construct(
        i0 as *mut ConsumeCodeCacheTask,
        rt::from_c_words::<unique_ptr<BackgroundDeserializeTask, default_delete<BackgroundDeserializeTask>>, 1>([i1]),
    );
    0
}

pub unsafe fn consume_code_cache_task_destroy_for_cxx(i0: usize) -> usize {
    ConsumeCodeCacheTask::destroy(i0 as *mut ConsumeCodeCacheTask);
    0
}

pub unsafe fn consume_code_cache_task_run_for_cxx(i0: usize) -> usize {
    ConsumeCodeCacheTask::run(i0 as *mut ConsumeCodeCacheTask);
    0
}

pub unsafe fn consume_code_cache_task_source_text_available_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    ConsumeCodeCacheTask::source_text_available(
        i0 as *mut ConsumeCodeCacheTask,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        i3 as *const ScriptOrigin,
    );
    0
}

pub unsafe fn consume_code_cache_task_should_merge_with_existing_script_for_cxx(i0: usize) -> usize {
    let r = ConsumeCodeCacheTask::should_merge_with_existing_script(i0 as *const ConsumeCodeCacheTask);
    r as usize
}

pub unsafe fn consume_code_cache_task_merge_with_existing_script_for_cxx(i0: usize) -> usize {
    ConsumeCodeCacheTask::merge_with_existing_script(i0 as *mut ConsumeCodeCacheTask);
    0
}

pub unsafe fn script_compiler_start_consuming_code_cache_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ScriptCompiler::start_consuming_code_cache(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<unique_ptr<CachedData, default_delete<CachedData>>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn script_compiler_start_consuming_code_cache_on_background_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ScriptCompiler::start_consuming_code_cache_on_background(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<unique_ptr<CachedData, default_delete<CachedData>>, 1>([i1]),
    );
    r as usize
}

impl ScriptCompiler {
    /// Compiles a streamed script (bound to current context).
    ///
    /// This can only be called after the streaming has finished
    /// (ScriptStreamingTask has been run). V8 doesn't construct the source string
    /// during streaming, so the embedder needs to pass the full source here.
    pub unsafe fn compile_streamed_source(
        context: Local<Context>,
        v8_source: *mut StreamedSource,
        full_source_string: Local<v8_primitive::String>,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal<v8_script::Script> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ScriptCompiler_Compile)
        );
        let i_isolate = PrepareForExecutionScope::i_isolate(api_scope);
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC2981.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.compile".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC2981.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedScript".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedScript".as_ptr(),
                h,
            );
        }
        let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
        if !compile_streamed_source(i_isolate, v8_source, full_source_string, origin).to_handle(&raw mut sfi) {
            Isolate::report_pending_messages(i_isolate, true);
            return MaybeLocal::new();
        }
        let generic =
            to_api_handle::<UnboundScript>(DirectHandle::<Object>::from_direct_handle_shared_function_info(sfi));
        if generic.base.base.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(EnterV8InternalScope::<InternalEscapableScope, false>::escape::<v8_script::Script>(
            api_scope as *mut EnterV8InternalScope<InternalEscapableScope, false>,
            UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(&raw const generic)),
        ))
    }
}

pub unsafe fn script_compiler_compile_for_cxx_streamed_source(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_streamed_source(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as *mut StreamedSource,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        i3 as *const ScriptOrigin,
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
        v8_source: *mut StreamedSource,
        full_source_string: Local<v8_primitive::String>,
        origin: *const ScriptOrigin,
    ) -> MaybeLocal<v8_script::Module> {
        rt::object!(
            api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_ScriptCompiler_Compile)
        );
        let i_isolate = PrepareForExecutionScope::i_isolate(api_scope);
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC3001.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.compile".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC3001.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedModule".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.CompileStreamedModule".as_ptr(),
                h,
            );
        }
        let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
        if !compile_streamed_source(i_isolate, v8_source, full_source_string, origin).to_handle(&raw mut sfi) {
            Isolate::report_pending_messages(i_isolate, true);
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(EnterV8InternalScope::<InternalEscapableScope, false>::escape::<v8_script::Module>(
            api_scope as *mut EnterV8InternalScope<InternalEscapableScope, false>,
            to_api_handle::<v8_script::Module>(DirectHandle::<Object>::from_direct_handle_source_text_module(
                Factory::new_source_text_module(Isolate::factory(i_isolate), sfi),
            )),
        ))
    }
}

pub unsafe fn script_compiler_compile_module_for_cxx_context(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ScriptCompiler::compile_module_context(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as *mut StreamedSource,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
        i3 as *const ScriptOrigin,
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
    r as usize
}

pub unsafe fn script_compiler_create_code_cache_for_cxx_unbound_module_script(i0: usize) -> usize {
    let r =
        ScriptCompiler::create_code_cache_unbound_module_script(rt::from_c_words::<Local<UnboundModuleScript>, 1>([
            i0,
        ]));
    r as usize
}

pub unsafe fn script_compiler_create_code_cache_for_function_for_cxx(i0: usize) -> usize {
    let r = ScriptCompiler::create_code_cache_for_function(rt::from_c_words::<Local<Function>, 1>([i0]));
    r as usize
}

impl v8_script::Script {
    /// A shorthand for ScriptCompiler::compile().
    pub unsafe fn compile(
        context: Local<Context>,
        source: Local<v8_primitive::String>,
        origin: *mut ScriptOrigin,
    ) -> MaybeLocal<Self> {
        if !origin.is_null() {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin(
                    source,
                    origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            return ScriptCompiler::compile(
                context,
                &raw mut script_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            );
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                source,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        ScriptCompiler::compile(
            context,
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
    }
}

pub unsafe fn script_compile_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_script::Script::compile(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as *mut ScriptOrigin,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_script::Script>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_construct_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::construct(i0 as *mut TryCatch, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn try_catch_destroy_for_cxx(i0: usize) -> usize {
    TryCatch::destroy(i0 as *mut TryCatch);
    0
}

pub unsafe fn try_catch_operator_new_for_cxx(i0: usize) -> usize {
    let r = TryCatch::operator_new(i0 as usize);
    r as usize
}

pub unsafe fn try_catch_operator_new_array_for_cxx(i0: usize) -> usize {
    let r = TryCatch::operator_new_array(i0 as usize);
    r as usize
}

pub unsafe fn try_catch_operator_delete_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::operator_delete(i0 as *mut rt::c_void, i1 as usize);
    0
}

pub unsafe fn try_catch_operator_delete_array_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::operator_delete_array(i0 as *mut rt::c_void, i1 as usize);
    0
}

pub unsafe fn try_catch_has_caught_for_cxx(i0: usize) -> usize {
    let r = TryCatch::has_caught(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_has_terminated_for_cxx(i0: usize) -> usize {
    let r = TryCatch::has_terminated(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_re_throw_for_cxx(i0: usize) -> usize {
    let r = TryCatch::re_throw(i0 as *mut TryCatch);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_exception_for_cxx(i0: usize) -> usize {
    let r = TryCatch::exception(i0 as *const TryCatch);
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
    let r = TryCatch::stack_trace(i0 as *const TryCatch, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_message_for_cxx(i0: usize) -> usize {
    let r = TryCatch::message(i0 as *const TryCatch);
    let w_r = rt::c_words::<Local<Message>, 1>(r);
    w_r[0]
}

pub unsafe fn try_catch_reset_for_cxx(i0: usize) -> usize {
    TryCatch::reset(i0 as *mut TryCatch);
    0
}

pub unsafe fn try_catch_reset_internal_for_cxx(i0: usize) -> usize {
    TryCatch::reset_internal(i0 as *mut TryCatch);
    0
}

pub unsafe fn try_catch_can_continue_for_cxx(i0: usize) -> usize {
    let r = TryCatch::can_continue(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_set_verbose_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_verbose(i0 as *mut TryCatch, i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_is_verbose_for_cxx(i0: usize) -> usize {
    let r = TryCatch::is_verbose(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_set_capture_message_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_capture_message(i0 as *mut TryCatch, i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_capture_message_for_cxx(i0: usize) -> usize {
    let r = TryCatch::capture_message(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_set_can_continue_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_can_continue(i0 as *mut TryCatch, i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_rethrow_for_cxx(i0: usize) -> usize {
    let r = TryCatch::rethrow(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_set_rethrow_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_rethrow(i0 as *mut TryCatch, i1 as u8 != 0);
    0
}

pub unsafe fn try_catch_is_internal_for_cxx(i0: usize) -> usize {
    let r = TryCatch::is_internal(i0 as *const TryCatch);
    r as usize
}

pub unsafe fn try_catch_set_is_internal_for_cxx(i0: usize, i1: usize) -> usize {
    TryCatch::set_is_internal(i0 as *mut TryCatch, i1 as u8 != 0);
    0
}

pub unsafe fn message_get_for_cxx(i0: usize) -> usize {
    let r = Message::get(i0 as *const Message);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_script_origin_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<ScriptOrigin, 40>(i0 as *mut ScriptOrigin, Message::get_script_origin(i1 as *const Message));
    i0
}

pub unsafe fn script_origin_verify_host_defined_options_for_cxx(i0: usize) -> usize {
    ScriptOrigin::verify_host_defined_options(i0 as *const ScriptOrigin);
    0
}

pub unsafe fn message_get_script_resource_name_for_cxx(i0: usize) -> usize {
    let r = Message::get_script_resource_name(i0 as *const Message);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_stack_trace_for_cxx(i0: usize) -> usize {
    let r = Message::get_stack_trace(i0 as *const Message);
    let w_r = rt::c_words::<Local<StackTrace>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_line_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Message::get_line_number(i0 as *const Message, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_start_position_for_cxx(i0: usize) -> usize {
    let r = Message::get_start_position(i0 as *const Message);
    r as usize
}

pub unsafe fn message_get_end_position_for_cxx(i0: usize) -> usize {
    let r = Message::get_end_position(i0 as *const Message);
    r as usize
}

pub unsafe fn message_error_level_for_cxx(i0: usize) -> usize {
    let r = Message::error_level(i0 as *const Message);
    r as usize
}

pub unsafe fn message_get_start_column_for_cxx(i0: usize) -> usize {
    let r = Message::get_start_column(i0 as *const Message);
    r as usize
}

pub unsafe fn message_get_wasm_function_index_for_cxx(i0: usize) -> usize {
    let r = Message::get_wasm_function_index(i0 as *const Message);
    r as usize
}

pub unsafe fn message_get_start_column_for_cxx_with_context(i0: usize, i1: usize) -> usize {
    let r = Message::get_start_column_with_context(i0 as *const Message, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_end_column_for_cxx(i0: usize) -> usize {
    let r = Message::get_end_column(i0 as *const Message);
    r as usize
}

pub unsafe fn message_get_end_column_for_cxx_with_context(i0: usize, i1: usize) -> usize {
    let r = Message::get_end_column_with_context(i0 as *const Message, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn message_is_shared_cross_origin_for_cxx(i0: usize) -> usize {
    let r = Message::is_shared_cross_origin(i0 as *const Message);
    r as usize
}

pub unsafe fn message_is_opaque_for_cxx(i0: usize) -> usize {
    let r = Message::is_opaque(i0 as *const Message);
    r as usize
}

pub unsafe fn message_get_source_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Message::get_source(i0 as *const Message, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn message_get_source_line_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Message::get_source_line(i0 as *const Message, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn message_print_current_stack_trace_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Message::print_current_stack_trace(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut ostream,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>>(i2),
    );
    0
}

impl Message {
    /// If provided, the callback can be used to selectively include
    /// or redact frames based on their script names. (true to include a frame)
    pub unsafe fn print_current_stack_trace(
        v8_isolate: *mut v8_isolate::Isolate,
        out: *mut ostream,
        should_include_frame_callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        let i_isolate = v8_isolate as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        Isolate::print_current_stack_trace(i_isolate, out, should_include_frame_callback);
    }
}

pub unsafe fn stack_trace_get_id_for_cxx(i0: usize) -> usize {
    let r = StackTrace::get_id(i0 as *const StackTrace);
    r as usize
}

pub unsafe fn stack_trace_get_frame_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = StackTrace::get_frame(i0 as *const StackTrace, i1 as *mut v8_isolate::Isolate, i2 as u32);
    let w_r = rt::c_words::<Local<StackFrame>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_get_frame_count_for_cxx(i0: usize) -> usize {
    let r = StackTrace::get_frame_count(i0 as *const StackTrace);
    r as usize
}

pub unsafe fn stack_trace_current_stack_trace_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = StackTrace::current_stack_trace(i0 as *mut v8_isolate::Isolate, i1 as i32, i2 as StackTraceOptions);
    let w_r = rt::c_words::<Local<StackTrace>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_current_script_name_or_source_url_for_cxx(i0: usize) -> usize {
    let r = StackTrace::current_script_name_or_source_url(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_trace_current_script_id_for_cxx(i0: usize) -> usize {
    let r = StackTrace::current_script_id(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn stack_trace_current_script_ids_and_contexts_for_cxx(i0: usize, i1: usize, i2: usize) -> [usize; 2] {
    let r = StackTrace::current_script_ids_and_contexts(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<span<ScriptIdAndContext>, 2>([i1, i2]),
    );
    rt::c_words::<span<ScriptIdAndContext>, 2>(r)
}

pub unsafe fn stack_trace_current_script_data_for_cxx(i0: usize, i1: usize, i2: usize) -> [usize; 2] {
    let r = StackTrace::current_script_data(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<span<StackTraceScriptData>, 2>([i1, i2]),
    );
    rt::c_words::<span<StackTraceScriptData>, 2>(r)
}

pub unsafe fn stack_frame_get_location_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_location(i0 as *const StackFrame);
    let w_r = rt::c_words::<Location, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_source_position_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_source_position(i0 as *const StackFrame);
    r as usize
}

pub unsafe fn stack_frame_get_script_id_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_id(i0 as *const StackFrame);
    r as usize
}

pub unsafe fn stack_frame_get_script_name_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_name(i0 as *const StackFrame);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_script_name_or_source_url_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_name_or_source_url(i0 as *const StackFrame);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_script_source_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_source(i0 as *const StackFrame);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_script_source_mapping_url_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_script_source_mapping_url(i0 as *const StackFrame);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_get_function_name_for_cxx(i0: usize) -> usize {
    let r = StackFrame::get_function_name(i0 as *const StackFrame);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn stack_frame_is_eval_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_eval(i0 as *const StackFrame);
    r as usize
}

pub unsafe fn stack_frame_is_constructor_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_constructor(i0 as *const StackFrame);
    r as usize
}

pub unsafe fn stack_frame_is_wasm_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_wasm(i0 as *const StackFrame);
    r as usize
}

pub unsafe fn stack_frame_is_user_java_script_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_user_java_script(i0 as *const StackFrame);
    r as usize
}

pub unsafe fn stack_frame_is_script_opaque_for_cxx(i0: usize) -> usize {
    let r = StackFrame::is_script_opaque(i0 as *const StackFrame);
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
    SharedValueConveyor::construct_move(i0 as *mut SharedValueConveyor, i1 as *mut SharedValueConveyor);
    0
}

pub unsafe fn shared_value_conveyor_destroy_for_cxx(i0: usize) -> usize {
    SharedValueConveyor::destroy(i0 as *mut SharedValueConveyor);
    0
}

pub unsafe fn shared_value_conveyor_assign_move_for_cxx(i0: usize, i1: usize) -> usize {
    let r = SharedValueConveyor::assign_move(i0 as *mut SharedValueConveyor, i1 as *mut SharedValueConveyor);
    r as usize
}

pub unsafe fn shared_value_conveyor_construct_for_cxx(i0: usize, i1: usize) -> usize {
    SharedValueConveyor::construct(i0 as *mut SharedValueConveyor, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn delegate_write_host_object_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::write_host_object(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_has_custom_host_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ValueSerializerDelegate::has_custom_host_object(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut v8_isolate::Isolate,
    );
    r as usize
}

pub unsafe fn delegate_is_host_object_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::is_host_object(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_shared_array_buffer_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::get_shared_array_buffer_id(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<SharedArrayBuffer>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_wasm_module_transfer_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::get_wasm_module_transfer_id(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_wasm::WasmModuleObject>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_adopt_shared_value_conveyor_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueSerializerDelegate::adopt_shared_value_conveyor(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut SharedValueConveyor,
    );
    r as usize
}

pub unsafe fn delegate_reallocate_buffer_memory_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ValueSerializerDelegate::reallocate_buffer_memory(
        i0 as *mut ValueSerializerDelegate,
        i1 as *mut rt::c_void,
        i2 as usize,
        i3 as *mut usize,
    );
    r as usize
}

pub unsafe fn delegate_free_buffer_memory_for_cxx(i0: usize, i1: usize) -> usize {
    ValueSerializerDelegate::free_buffer_memory(i0 as *mut ValueSerializerDelegate, i1 as *mut rt::c_void);
    0
}

pub unsafe fn value_serializer_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueSerializer::construct(
        i0 as *mut v8_value_serializer::ValueSerializer,
        i1 as *mut v8_isolate::Isolate,
        SharedImmutableArrayBufferMode::from_raw(i2 as i32),
    );
    0
}

pub unsafe fn value_serializer_construct_for_cxx_with_delegate(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_value_serializer::ValueSerializer::construct_with_delegate(
        i0 as *mut v8_value_serializer::ValueSerializer,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut ValueSerializerDelegate,
        SharedImmutableArrayBufferMode::from_raw(i3 as i32),
    );
    0
}

pub unsafe fn value_serializer_destroy_for_cxx(i0: usize) -> usize {
    v8_value_serializer::ValueSerializer::destroy(i0 as *mut v8_value_serializer::ValueSerializer);
    0
}

pub unsafe fn value_serializer_write_header_for_cxx(i0: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_header(i0 as *mut v8_value_serializer::ValueSerializer);
    0
}

pub unsafe fn value_serializer_set_treat_array_buffer_views_as_host_objects_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::set_treat_array_buffer_views_as_host_objects(
        i0 as *mut v8_value_serializer::ValueSerializer,
        i1 as u8 != 0,
    );
    0
}

pub unsafe fn value_serializer_release_shared_immutable_backing_stores_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::release_shared_immutable_backing_stores(
        i0 as *mut VectorBackingStore,
        i1 as *mut v8_value_serializer::ValueSerializer,
    );
    i0
}

pub unsafe fn value_serializer_write_value_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_value_serializer::ValueSerializer::write_value(
        i0 as *mut v8_value_serializer::ValueSerializer,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_serializer_release_for_cxx(i0: usize) -> [usize; 2] {
    let r = v8_value_serializer::ValueSerializer::release(i0 as *mut v8_value_serializer::ValueSerializer);
    rt::c_words::<pair<*mut u8, usize>, 2>(r)
}

pub unsafe fn value_serializer_transfer_array_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueSerializer::transfer_array_buffer(
        i0 as *mut v8_value_serializer::ValueSerializer,
        i1 as u32,
        rt::from_c_words::<Local<ArrayBuffer>, 1>([i2]),
    );
    0
}

pub unsafe fn value_serializer_write_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_uint32(i0 as *mut v8_value_serializer::ValueSerializer, i1 as u32);
    0
}

pub unsafe fn value_serializer_write_uint64_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_uint64(i0 as *mut v8_value_serializer::ValueSerializer, i1 as usize);
    0
}

pub unsafe fn value_serializer_write_double_for_cxx(i0: usize, f0: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_double(
        i0 as *mut v8_value_serializer::ValueSerializer,
        f64::from_bits(f0 as u64),
    );
    0
}

pub unsafe fn value_serializer_write_raw_bytes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueSerializer::write_raw_bytes(
        i0 as *mut v8_value_serializer::ValueSerializer,
        i1 as *const rt::c_void,
        i2 as usize,
    );
    0
}

pub unsafe fn delegate_read_host_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ValueDeserializerDelegate::read_host_object(
        i0 as *mut ValueDeserializerDelegate,
        i1 as *mut v8_isolate::Isolate,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_wasm_module_from_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueDeserializerDelegate::get_wasm_module_from_id(
        i0 as *mut ValueDeserializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        i2 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_shared_array_buffer_from_id_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ValueDeserializerDelegate::get_shared_array_buffer_from_id(
        i0 as *mut ValueDeserializerDelegate,
        i1 as *mut v8_isolate::Isolate,
        i2 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn delegate_get_shared_value_conveyor_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ValueDeserializerDelegate::get_shared_value_conveyor(
        i0 as *mut ValueDeserializerDelegate,
        i1 as *mut v8_isolate::Isolate,
    );
    r as usize
}

pub unsafe fn value_deserializer_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_value_serializer::ValueDeserializer::construct(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as *mut v8_isolate::Isolate,
        i2 as *const u8,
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
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as *mut v8_isolate::Isolate,
        i2 as *const u8,
        i3 as usize,
        i4 as *mut ValueDeserializerDelegate,
    );
    0
}

pub unsafe fn value_deserializer_destroy_for_cxx(i0: usize) -> usize {
    v8_value_serializer::ValueDeserializer::destroy(i0 as *mut v8_value_serializer::ValueDeserializer);
    0
}

pub unsafe fn value_deserializer_read_header_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_header(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_deserializer_set_supports_legacy_wire_format_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueDeserializer::set_supports_legacy_wire_format(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as u8 != 0,
    );
    0
}

pub unsafe fn value_deserializer_get_wire_format_version_for_cxx(i0: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::get_wire_format_version(
        i0 as *const v8_value_serializer::ValueDeserializer,
    );
    r as usize
}

pub unsafe fn value_deserializer_read_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_value(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn value_deserializer_transfer_array_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueDeserializer::transfer_array_buffer(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as u32,
        rt::from_c_words::<Local<ArrayBuffer>, 1>([i2]),
    );
    0
}

pub unsafe fn value_deserializer_transfer_shared_array_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_value_serializer::ValueDeserializer::transfer_shared_array_buffer(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as u32,
        rt::from_c_words::<Local<SharedArrayBuffer>, 1>([i2]),
    );
    0
}

pub unsafe fn value_deserializer_set_shared_immutable_backing_stores_for_cxx(i0: usize, i1: usize) -> usize {
    v8_value_serializer::ValueDeserializer::set_shared_immutable_backing_stores(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as *mut VectorBackingStore,
    );
    0
}

pub unsafe fn value_deserializer_read_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_uint32(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as *mut u32,
    );
    r as usize
}

pub unsafe fn value_deserializer_read_uint64_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_uint64(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as *mut usize,
    );
    r as usize
}

pub unsafe fn value_deserializer_read_double_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_double(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as *mut f64,
    );
    r as usize
}

pub unsafe fn value_deserializer_read_raw_bytes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_value_serializer::ValueDeserializer::read_raw_bytes(
        i0 as *mut v8_value_serializer::ValueDeserializer,
        i1 as usize,
        i2 as *mut *const rt::c_void,
    );
    r as usize
}

pub unsafe fn value_full_is_undefined_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_undefined(i0 as *const Value);
    r as usize
}

pub unsafe fn value_full_is_null_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_null(i0 as *const Value);
    r as usize
}

pub unsafe fn value_full_is_true_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_true(i0 as *const Value);
    r as usize
}

pub unsafe fn value_full_is_false_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_false(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_primitive_for_cxx(i0: usize) -> usize {
    let r = Value::is_primitive(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_function_for_cxx(i0: usize) -> usize {
    let r = Value::is_function(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_name_for_cxx(i0: usize) -> usize {
    let r = Value::is_name(i0 as *const Value);
    r as usize
}

pub unsafe fn value_full_is_string_for_cxx(i0: usize) -> usize {
    let r = Value::full_is_string(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_symbol_for_cxx(i0: usize) -> usize {
    let r = Value::is_symbol(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_array_buffer_base_for_cxx(i0: usize) -> usize {
    let r = Value::is_array_buffer_base(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_array_buffer_for_cxx(i0: usize) -> usize {
    let r = Value::is_array_buffer(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_array_buffer_view_for_cxx(i0: usize) -> usize {
    let r = Value::is_array_buffer_view(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_typed_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_typed_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_bigint64_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_bigint64_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_big_uint64_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_big_uint64_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_float16_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_float16_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_float32_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_float32_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_float64_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_float64_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_int16_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_int16_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_int32_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_int32_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_int8_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_int8_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_uint16_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint16_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_uint32_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint32_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_uint8_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint8_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_uint8_clamped_array_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint8_clamped_array(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_data_view_for_cxx(i0: usize) -> usize {
    let r = Value::is_data_view(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_shared_array_buffer_for_cxx(i0: usize) -> usize {
    let r = Value::is_shared_array_buffer(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_number_for_cxx(i0: usize) -> usize {
    let r = Value::is_number(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_bigint_for_cxx(i0: usize) -> usize {
    let r = Value::is_bigint(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_proxy_for_cxx(i0: usize) -> usize {
    let r = Value::is_proxy(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_arguments_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_arguments_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_bigint_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_bigint_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_boolean_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_boolean_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_number_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_number_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_string_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_string_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_symbol_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_symbol_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_date_for_cxx(i0: usize) -> usize {
    let r = Value::is_date(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_map_for_cxx(i0: usize) -> usize {
    let r = Value::is_map(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_set_for_cxx(i0: usize) -> usize {
    let r = Value::is_set(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_wasm_memory_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_wasm_memory_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_wasm_module_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_wasm_module_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_wasm_null_for_cxx(i0: usize) -> usize {
    let r = Value::is_wasm_null(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_weak_map_for_cxx(i0: usize) -> usize {
    let r = Value::is_weak_map(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_weak_set_for_cxx(i0: usize) -> usize {
    let r = Value::is_weak_set(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_weak_ref_for_cxx(i0: usize) -> usize {
    let r = Value::is_weak_ref(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_boolean_for_cxx(i0: usize) -> usize {
    let r = Value::is_boolean(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_external_for_cxx(i0: usize) -> usize {
    let r = Value::is_external(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_int32_for_cxx(i0: usize) -> usize {
    let r = Value::is_int32(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_uint32_for_cxx(i0: usize) -> usize {
    let r = Value::is_uint32(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_native_error_for_cxx(i0: usize) -> usize {
    let r = Value::is_native_error(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_regexp_for_cxx(i0: usize) -> usize {
    let r = Value::is_regexp(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_async_function_for_cxx(i0: usize) -> usize {
    let r = Value::is_async_function(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_generator_function_for_cxx(i0: usize) -> usize {
    let r = Value::is_generator_function(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_generator_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_generator_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_map_iterator_for_cxx(i0: usize) -> usize {
    let r = Value::is_map_iterator(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_set_iterator_for_cxx(i0: usize) -> usize {
    let r = Value::is_set_iterator(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_promise_for_cxx(i0: usize) -> usize {
    let r = Value::is_promise(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_module_namespace_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_module_namespace_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_is_deferred_module_namespace_object_for_cxx(i0: usize) -> usize {
    let r = Value::is_deferred_module_namespace_object(i0 as *const Value);
    r as usize
}

pub unsafe fn value_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_string(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_detail_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_detail_string(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_object(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_bigint_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_bigint(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn value_boolean_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::boolean_value(i0 as *const Value, i1 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn value_to_primitive_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_primitive(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Primitive>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_numeric_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_numeric(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Numeric>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_boolean_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_boolean(i0 as *const Value, i1 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Boolean>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_number_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_number(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_integer_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_integer(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Integer>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_int32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_int32(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Int32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_uint32(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Uint32>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_from_never_read_only_space_object_for_cxx(i0: usize) -> usize {
    let r = isolate_from_never_read_only_space_object(i0 as usize);
    r as usize
}

pub unsafe fn should_throw_on_error_for_cxx(i0: usize) -> usize {
    let r = should_throw_on_error(i0 as *mut Isolate);
    r as usize
}

/// Returns if we need to throw when an error occurs. This infers the language
/// mode based on the current context and the closure. This returns true if the
/// language mode is strict.
pub unsafe fn should_throw_on_error(i_isolate: *mut Isolate) -> bool {
    matches!(get_should_throw(i_isolate, nothing_should_throw()), ShouldThrow::ThrowOnError)
}

pub unsafe fn internals_check_initialized_impl_for_cxx(i0: usize) -> usize {
    Internals::check_initialized_impl(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn value_check_cast_for_cxx(i0: usize) -> usize {
    Value::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn external_check_cast_for_cxx(i0: usize) -> usize {
    External::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn object_check_cast_for_cxx(i0: usize) -> usize {
    v8_object::Object::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn function_check_cast_for_cxx(i0: usize) -> usize {
    Function::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn boolean_check_cast_for_cxx(i0: usize) -> usize {
    Boolean::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn name_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::Name::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn string_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::String::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn symbol_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::Symbol::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn private_check_cast_for_cxx(i0: usize) -> usize {
    Private::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn fixed_array_check_cast_for_cxx(i0: usize) -> usize {
    v8_data::FixedArray::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn module_request_check_cast_for_cxx(i0: usize) -> usize {
    ModuleRequest::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn module_check_cast_for_cxx(i0: usize) -> usize {
    v8_script::Module::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn numeric_check_cast_for_cxx(i0: usize) -> usize {
    Numeric::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn number_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::Number::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn integer_check_cast_for_cxx(i0: usize) -> usize {
    Integer::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn int32_check_cast_for_cxx(i0: usize) -> usize {
    Int32::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn uint32_check_cast_for_cxx(i0: usize) -> usize {
    Uint32::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn bigint_check_cast_for_cxx(i0: usize) -> usize {
    v8_primitive::BigInt::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn context_check_cast_for_cxx(i0: usize) -> usize {
    Context::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn array_check_cast_for_cxx(i0: usize) -> usize {
    Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn map_check_cast_for_cxx(i0: usize) -> usize {
    Map::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn set_check_cast_for_cxx(i0: usize) -> usize {
    Set::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn promise_check_cast_for_cxx(i0: usize) -> usize {
    Promise::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn resolver_check_cast_for_cxx(i0: usize) -> usize {
    PromiseResolver::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn proxy_check_cast_for_cxx(i0: usize) -> usize {
    Proxy::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn wasm_memory_object_check_cast_for_cxx(i0: usize) -> usize {
    v8_wasm::WasmMemoryObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn wasm_module_object_check_cast_for_cxx(i0: usize) -> usize {
    v8_wasm::WasmModuleObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn cpp_heap_external_check_cast_for_cxx(i0: usize) -> usize {
    CppHeapExternal::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn backing_store_destroy_for_cxx(i0: usize) -> usize {
    v8_array_buffer::BackingStore::destroy(i0 as *mut v8_array_buffer::BackingStore);
    0
}

pub unsafe fn backing_store_data_for_cxx(i0: usize) -> usize {
    let r = v8_array_buffer::BackingStore::data(i0 as *const v8_array_buffer::BackingStore);
    r as usize
}

pub unsafe fn backing_store_byte_length_for_cxx(i0: usize) -> usize {
    let r = v8_array_buffer::BackingStore::byte_length(i0 as *const v8_array_buffer::BackingStore);
    r as usize
}

pub unsafe fn backing_store_byte_span_for_cxx(i0: usize) -> [usize; 2] {
    let r = v8_array_buffer::BackingStore::byte_span(i0 as *const v8_array_buffer::BackingStore);
    rt::c_words::<span<u8>, 2>(r)
}

pub unsafe fn backing_store_max_byte_length_for_cxx(i0: usize) -> usize {
    let r = v8_array_buffer::BackingStore::max_byte_length(i0 as *const v8_array_buffer::BackingStore);
    r as usize
}

pub unsafe fn backing_store_is_shared_for_cxx(i0: usize) -> usize {
    let r = v8_array_buffer::BackingStore::is_shared(i0 as *const v8_array_buffer::BackingStore);
    r as usize
}

pub unsafe fn backing_store_is_immutable_for_cxx(i0: usize) -> usize {
    let r = v8_array_buffer::BackingStore::is_immutable(i0 as *const v8_array_buffer::BackingStore);
    r as usize
}

pub unsafe fn backing_store_is_resizable_by_user_java_script_for_cxx(i0: usize) -> usize {
    let r = v8_array_buffer::BackingStore::is_resizable_by_user_java_script(i0 as *const v8_array_buffer::BackingStore);
    r as usize
}

pub unsafe fn backing_store_empty_deleter_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_array_buffer::BackingStore::empty_deleter(i0 as *mut rt::c_void, i1 as usize, i2 as *mut rt::c_void);
    0
}

pub unsafe fn array_buffer_base_get_backing_store_for_cxx(i0: usize) -> [usize; 2] {
    let r = ArrayBufferBase::get_backing_store(i0 as *mut ArrayBufferBase);
    rt::c_words::<shared_ptr<v8_array_buffer::BackingStore>, 2>(r)
}

pub unsafe fn array_buffer_base_data_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::data(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_base_is_resizable_by_user_java_script_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_resizable_by_user_java_script(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_base_check_cast_for_cxx(i0: usize) -> usize {
    ArrayBufferBase::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn array_buffer_check_cast_for_cxx(i0: usize) -> usize {
    ArrayBuffer::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn array_buffer_view_check_cast_for_cxx(i0: usize) -> usize {
    ArrayBufferView::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn typed_array_check_cast_for_cxx(i0: usize) -> usize {
    TypedArray::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn bigint64_array_check_cast_for_cxx(i0: usize) -> usize {
    BigInt64Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn big_uint64_array_check_cast_for_cxx(i0: usize) -> usize {
    BigUint64Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn float16_array_check_cast_for_cxx(i0: usize) -> usize {
    Float16Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn float32_array_check_cast_for_cxx(i0: usize) -> usize {
    Float32Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn float64_array_check_cast_for_cxx(i0: usize) -> usize {
    Float64Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn int16_array_check_cast_for_cxx(i0: usize) -> usize {
    Int16Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn int32_array_check_cast_for_cxx(i0: usize) -> usize {
    Int32Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn int8_array_check_cast_for_cxx(i0: usize) -> usize {
    Int8Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn uint16_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint16Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn uint32_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint32Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn uint8_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint8Array::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn uint8_clamped_array_check_cast_for_cxx(i0: usize) -> usize {
    Uint8ClampedArray::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn data_view_check_cast_for_cxx(i0: usize) -> usize {
    DataView::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn shared_array_buffer_check_cast_for_cxx(i0: usize) -> usize {
    SharedArrayBuffer::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn date_check_cast_for_cxx(i0: usize) -> usize {
    Date::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn string_object_check_cast_for_cxx(i0: usize) -> usize {
    StringObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn symbol_object_check_cast_for_cxx(i0: usize) -> usize {
    SymbolObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn number_object_check_cast_for_cxx(i0: usize) -> usize {
    NumberObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn bigint_object_check_cast_for_cxx(i0: usize) -> usize {
    BigIntObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn boolean_object_check_cast_for_cxx(i0: usize) -> usize {
    BooleanObject::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn regexp_check_cast_for_cxx(i0: usize) -> usize {
    RegExp::check_cast(i0 as *mut Value);
    0
}

pub unsafe fn value_number_value_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = Value::number_value(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    rt::c_words::<Maybe<f64>, 2>(r)
}

pub unsafe fn value_integer_value_for_cxx(i0: usize, i1: usize) -> [usize; 2] {
    let r = Value::integer_value(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    rt::c_words::<Maybe<isize>, 2>(r)
}

pub unsafe fn value_int32_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::int32_value(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<i32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_uint32_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::uint32_value(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_to_array_index_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::to_array_index(i0 as *const Value, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Uint32>, 1>(r);
    w_r[0]
}

pub unsafe fn value_equals_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Value::equals(
        i0 as *const Value,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_strict_equals_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::strict_equals(i0 as *const Value, rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn value_same_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::same_value(i0 as *const Value, rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn value_type_of_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Value::type_of(i0 as *mut Value, i1 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn value_instance_of_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Value::instance_of(
        i0 as *mut Value,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_object::Object>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn value_get_hash_for_cxx(i0: usize) -> usize {
    let r = Value::get_hash(i0 as *mut Value);
    r as usize
}

pub unsafe fn object_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::set(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_for_cxx_with_receiver(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_object::Object::set_with_receiver(
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_create_data_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::create_data_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_create_data_property_for_cxx_u32(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::create_data_property_u32(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_construct_for_cxx(i0: usize) -> usize {
    PropertyDescriptor::construct(i0 as *mut PropertyDescriptor);
    0
}

pub unsafe fn property_descriptor_construct_for_cxx_with_value(i0: usize, i1: usize) -> usize {
    PropertyDescriptor::construct_with_value(i0 as *mut PropertyDescriptor, rt::from_c_words::<Local<Value>, 1>([i1]));
    0
}

pub unsafe fn property_descriptor_construct_for_cxx_with_value_and_writable(i0: usize, i1: usize, i2: usize) -> usize {
    PropertyDescriptor::construct_with_value_and_writable(
        i0 as *mut PropertyDescriptor,
        rt::from_c_words::<Local<Value>, 1>([i1]),
        i2 as u8 != 0,
    );
    0
}

pub unsafe fn property_descriptor_construct_for_cxx_with_get(i0: usize, i1: usize, i2: usize) -> usize {
    PropertyDescriptor::construct_with_get(
        i0 as *mut PropertyDescriptor,
        rt::from_c_words::<Local<Value>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn property_descriptor_destroy_for_cxx(i0: usize) -> usize {
    PropertyDescriptor::destroy(i0 as *mut PropertyDescriptor);
    0
}

pub unsafe fn property_descriptor_value_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::value(i0 as *const PropertyDescriptor);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_get_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::get(i0 as *const PropertyDescriptor);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_set_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::set(i0 as *const PropertyDescriptor);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn property_descriptor_has_value_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_value(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_has_get_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_get(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_has_set_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_set(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_writable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::writable(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_has_writable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_writable(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_set_enumerable_for_cxx(i0: usize, i1: usize) -> usize {
    PropertyDescriptor::set_enumerable(i0 as *mut PropertyDescriptor, i1 as u8 != 0);
    0
}

pub unsafe fn property_descriptor_enumerable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::enumerable(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_has_enumerable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_enumerable(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_set_configurable_for_cxx(i0: usize, i1: usize) -> usize {
    PropertyDescriptor::set_configurable(i0 as *mut PropertyDescriptor, i1 as u8 != 0);
    0
}

pub unsafe fn property_descriptor_configurable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::configurable(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn property_descriptor_has_configurable_for_cxx(i0: usize) -> usize {
    let r = PropertyDescriptor::has_configurable(i0 as *const PropertyDescriptor);
    r as usize
}

pub unsafe fn object_define_own_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_object::Object::define_own_property(
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        i3 as *mut PropertyDescriptor,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_private_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::set_private(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_for_cxx_with_receiver(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::get_with_receiver(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<MaybeLocal<v8_object::Object>, 1>([i3]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_u32(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_try_get_with_no_side_effects_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::try_get_with_no_side_effects(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_private_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_private(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_property_attributes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_property_attributes(
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        i3 as *mut PropertyAttribute,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_own_property_descriptor_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_own_property_descriptor(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_prototype_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_prototype(i0 as *mut v8_object::Object);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_prototype_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::set_prototype(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_find_instance_in_prototype_chain_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::find_instance_in_prototype_chain(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<FunctionTemplate>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_property_names_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_property_names(
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_own_property_names_for_cxx_with_filter(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::get_own_property_names_with_filter(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as PropertyFilter,
        KeyConversionMode::from_raw(i3 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn object_object_proto_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::object_proto_to_string(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_constructor_name_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_constructor_name(i0 as *mut v8_object::Object);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_integrity_level_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::set_integrity_level(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        IntegrityLevel::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_delete_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::delete(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_delete_private_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::delete_private(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_private_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_private(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Private>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_delete_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::delete_u32(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_u32(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_accessor(
    context: Local<Context>,
    self_: *mut v8_object::Object,
    name: Local<v8_primitive::Name>,
    getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
    setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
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
        return just::<bool>(false);
    }
    let obj = cast::<Handle<JSReceiver>, Handle<JSObject>, JSObject, JSReceiver>(Utils::open_handle_object(self_));
    let info = make_accessor_info(i_isolate, name, getter, setter, data, replace_on_access);
    AccessorInfo::set_getter_side_effect_type(info.arrow().arrow().arrow(), getter_side_effect_type);
    AccessorInfo::set_setter_side_effect_type(info.arrow().arrow().arrow(), setter_side_effect_type);
    if info.is_null() {
        return Maybe::<bool>::new();
    }
    let fast = JSReceiver::has_fast_properties(obj.arrow().arrow() as *const JSReceiver);
    let mut result = DirectHandle::<Object>::new();
    let accessor_name = DirectHandle::<Name>::with_object(AccessorInfo::name(info.arrow().arrow().arrow()), i_isolate);
    let attrs = attributes;
    if !JSObject::set_accessor(DirectHandle::<JSObject>::from_handle(obj), accessor_name, info, attrs)
        .to_handle(&raw mut result)
    {
        return Maybe::<bool>::new();
    }
    if is_undefined_object(result.deref_object()) {
        return just::<bool>(false);
    }
    if fast {
        JSObject::migrate_slow_to_fast(DirectHandle::<JSObject>::from_handle(obj), 0, c"APISetAccessor".as_ptr());
    }
    just::<bool>(true)
}

pub unsafe fn object_set_accessor_property_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    v8_object::Object::set_accessor_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
        rt::from_c_words::<Local<Function>, 1>([i3]),
        i4 as PropertyAttribute,
    );
    0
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>>(i3),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>>(i4),
        rt::from_c_words::<Local<Data>, 1>([i5]),
        s0 as PropertyAttribute,
        SideEffectType::from_raw(s1 as i32),
        SideEffectType::from_raw(s2 as i32),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

impl v8_object::Object {
    /// Sets a native data property like Template::set_native_data_property, but
    /// this method sets on this object directly.
    pub unsafe fn set_native_data_property(
        this: *mut Self,
        context: Local<Context>,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
        setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
        data: Local<Data>,
        attributes: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) -> Maybe<bool> {
        object_set_accessor(
            context,
            this,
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>>(i3),
        rt::from_c_words::<Local<Data>, 1>([i4]),
        i5 as PropertyAttribute,
        SideEffectType::from_raw(s0 as i32),
        SideEffectType::from_raw(s1 as i32),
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
        this: *mut Self,
        context: Local<Context>,
        name: Local<v8_primitive::Name>,
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        attributes: PropertyAttribute,
        getter_side_effect_type: SideEffectType,
        setter_side_effect_type: SideEffectType,
    ) -> Maybe<bool> {
        object_set_accessor(
            context,
            this,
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

pub unsafe fn object_has_own_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_own_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_own_property_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_own_property_u32(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_real_named_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_real_named_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_real_indexed_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_real_indexed_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as u32,
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_real_named_callback_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::has_real_named_callback_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn object_has_named_lookup_interceptor_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::has_named_lookup_interceptor(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_has_indexed_lookup_interceptor_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::has_indexed_lookup_interceptor(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_get_real_named_property_in_prototype_chain_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_real_named_property_in_prototype_chain(
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_real_named_property_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_real_named_property(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_real_named_property_attributes_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::get_real_named_property_attributes(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::Name>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<u32>, 1>(r);
    w_r[0]
}

pub unsafe fn object_clone_for_cxx_with_isolate(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::clone_with_isolate(i0 as *mut v8_object::Object, i1 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_clone_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::clone(i0 as *mut v8_object::Object);
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_for_cxx_with_isolate(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_creation_context_with_isolate(
        i0 as *mut v8_object::Object,
        i1 as *mut v8_isolate::Isolate,
    );
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_creation_context(i0 as *mut v8_object::Object);
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_checked_for_cxx_with_isolate(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::get_creation_context_checked_with_isolate(
        i0 as *mut v8_object::Object,
        i1 as *mut v8_isolate::Isolate,
    );
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn object_get_creation_context_checked_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_creation_context_checked(i0 as *mut v8_object::Object);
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
        i0 as *mut v8_object::Object,
        i1 as *mut v8_isolate::Isolate,
        i2 as i32,
        i3 as u16,
    );
    r as usize
}

pub unsafe fn object_get_aligned_pointer_from_embedder_data_in_creation_context_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = v8_object::Object::get_aligned_pointer_from_embedder_data_in_creation_context(
        i0 as *mut v8_object::Object,
        i1 as i32,
        i2 as u16,
    );
    r as usize
}

pub unsafe fn object_get_aligned_pointer_from_embedder_data_in_creation_context_for_cxx_isolate_cpp_heap_pointer_tag(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_object::Object::get_aligned_pointer_from_embedder_data_in_creation_context_isolate_cpp_heap_pointer_tag(
        i0 as *mut v8_object::Object,
        i1 as *mut v8_isolate::Isolate,
        i2 as i32,
        i3 as CppHeapPointerTag,
    );
    r as usize
}

pub unsafe fn object_get_identity_hash_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::get_identity_hash(i0 as *mut v8_object::Object);
    r as usize
}

pub unsafe fn object_is_callable_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_callable(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_is_constructor_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_constructor(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_is_api_wrapper_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_api_wrapper(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_is_undetectable_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::is_undetectable(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_call_as_function_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = v8_object::Object::call_as_function(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        i3 as i32,
        i4 as *mut Local<Value>,
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn object_call_as_constructor_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::call_as_constructor(
        i0 as *mut v8_object::Object,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as i32,
        i3 as *mut Local<Value>,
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
            Local::<Signature>::new(),
            length,
            behavior,
            true,
            Local::<Private>::new(),
            side_effect_type,
            &span::<CFunction, *const CFunction>::new(),
        );
        FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&Utils::to_local_function_template_info(templ)),
            context,
        )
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
        i0 as *const Function,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as i32,
        i3 as *mut Local<Value>,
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
        i0 as *const Function,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as i32,
        i3 as *mut Local<Value>,
        SideEffectType::from_raw(i4 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn function_call_for_cxx_isolate(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    let r = Function::call_isolate(
        i0 as *mut Function,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Context>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
        i4 as i32,
        i5 as *mut Local<Value>,
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_call_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = Function::call(
        i0 as *mut Function,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        i3 as i32,
        i4 as *mut Local<Value>,
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_set_name_for_cxx(i0: usize, i1: usize) -> usize {
    Function::set_name(i0 as *mut Function, rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]));
    0
}

pub unsafe fn function_get_name_for_cxx(i0: usize) -> usize {
    let r = Function::get_name(i0 as *const Function);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_inferred_name_for_cxx(i0: usize) -> usize {
    let r = Function::get_inferred_name(i0 as *const Function);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_debug_name_for_cxx(i0: usize) -> usize {
    let r = Function::get_debug_name(i0 as *const Function);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_script_origin_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<ScriptOrigin, 40>(i0 as *mut ScriptOrigin, Function::get_script_origin(i1 as *const Function));
    i0
}

pub unsafe fn function_get_script_line_number_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_line_number(i0 as *const Function);
    r as usize
}

impl Function {
    /// Returns zero based line number of function body and
    /// k_line_offset_not_found if no information available.
    pub unsafe fn get_script_line_number(this: *const Self) -> i32 {
        let self_ = Utils::open_direct_handle_function(this).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(self_);
        let shared = JSFunction::shared(func.arrow());
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow())) {
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow(),
                )),
                Isolate::Current(),
            );
            return Script::get_line_number_script(script, SharedFunctionInfo::start_position(shared.arrow()));
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }
}

pub unsafe fn function_get_script_column_number_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_column_number(i0 as *const Function);
    r as usize
}

impl Function {
    /// Returns zero based column number of function body and
    /// k_line_offset_not_found if no information available.
    pub unsafe fn get_script_column_number(this: *const Self) -> i32 {
        let self_ = Utils::open_direct_handle_function(this).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(self_);
        let shared = JSFunction::shared(func.arrow());
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow())) {
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow(),
                )),
                Isolate::Current(),
            );
            return Script::get_column_number_script(script, SharedFunctionInfo::start_position(shared.arrow()));
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }
}

pub unsafe fn function_get_script_location_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_location(i0 as *const Function);
    let w_r = rt::c_words::<Location, 1>(r);
    w_r[0]
}

pub unsafe fn function_get_script_start_position_for_cxx(i0: usize) -> usize {
    let r = Function::get_script_start_position(i0 as *const Function);
    r as usize
}

impl Function {
    /// Returns zero based start position (character offset) of function body and
    /// k_line_offset_not_found if no information available.
    pub unsafe fn get_script_start_position(this: *const Self) -> i32 {
        let self_ = Utils::open_direct_handle_function(this).deref();
        if !is_js_function_heap_object(self_.base) {
            return *LINE_OFFSET_NOT_FOUND.p();
        }
        let func = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(self_);
        let shared = JSFunction::shared(func.arrow());
        if is_script_heap_object(SharedFunctionInfo::script(shared.arrow())) {
            return SharedFunctionInfo::start_position(shared.arrow());
        }
        *LINE_OFFSET_NOT_FOUND.p()
    }
}

pub unsafe fn function_script_id_for_cxx(i0: usize) -> usize {
    let r = Function::script_id(i0 as *const Function);
    r as usize
}

pub unsafe fn function_get_bound_function_for_cxx(i0: usize) -> usize {
    let r = Function::get_bound_function(i0 as *const Function);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn function_experimental_is_nop_function_for_cxx(i0: usize) -> usize {
    let r = Function::experimental_is_nop_function(i0 as *const Function);
    r as usize
}

pub unsafe fn function_function_proto_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Function::function_proto_to_string(i0 as *mut Function, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn name_get_identity_hash_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Name::get_identity_hash(i0 as *mut v8_primitive::Name);
    r as usize
}

pub unsafe fn string_length_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::length(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_is_one_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_one_byte(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_contains_only_one_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::contains_only_one_byte(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_utf8_length_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::utf8_length(i0 as *const v8_primitive::String, i1 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn string_write_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    v8_primitive::String::write(
        i0 as *const v8_primitive::String,
        i1 as *mut v8_isolate::Isolate,
        i2 as u32,
        i3 as u32,
        i4 as *mut u16,
        i5 as i32,
    );
    0
}

pub unsafe fn string_write_one_byte_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    v8_primitive::String::write_one_byte(
        i0 as *const v8_primitive::String,
        i1 as *mut v8_isolate::Isolate,
        i2 as u32,
        i3 as u32,
        i4 as *mut u8,
        i5 as i32,
    );
    0
}

pub unsafe fn string_write_utf8_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize, i5: usize) -> usize {
    let r = v8_primitive::String::write_utf8(
        i0 as *const v8_primitive::String,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut i8,
        i3 as usize,
        i4 as i32,
        i5 as *mut usize,
    );
    r as usize
}

pub unsafe fn string_is_external_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_external(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_is_external_two_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_external_two_byte(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_is_external_one_byte_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::is_external_one_byte(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_internalize_string_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::internalize_string(i0 as *mut v8_primitive::String, i1 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_is_in_string_table_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::is_in_string_table(i0 as *const v8_primitive::String, i1 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn string_verify_external_string_resource_base_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_primitive::String::verify_external_string_resource_base(
        i0 as *const v8_primitive::String,
        i1 as *const ExternalStringResourceBase,
        StringEncoding::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn external_string_resource_update_data_cache_for_cxx(i0: usize) -> usize {
    ExternalStringResource::update_data_cache(i0 as *mut ExternalStringResource);
    0
}

impl ExternalStringResource {
    /// Update {cached_data} with the data from the underlying buffer. This can
    /// be called only for cacheable resources.
    pub unsafe fn update_data_cache(this: *mut Self) {
        (*this).cached_data = ((**(this as *const *const ExternalStringResourceVtable)).data)(this);
    }
}

pub unsafe fn external_string_resource_check_cached_data_invariants_for_cxx(i0: usize) -> usize {
    ExternalStringResource::check_cached_data_invariants(i0 as *const ExternalStringResource);
    0
}

pub unsafe fn external_one_byte_string_resource_update_data_cache_for_cxx(i0: usize) -> usize {
    ExternalOneByteStringResource::update_data_cache(i0 as *mut ExternalOneByteStringResource);
    0
}

impl ExternalOneByteStringResource {
    /// Update {cached_data} with the data from the underlying buffer. This can
    /// be called only for cacheable resources.
    pub unsafe fn update_data_cache(this: *mut Self) {
        (*this).cached_data = ((**(this as *const *const ExternalOneByteStringResourceVtable)).data)(this);
    }
}

pub unsafe fn external_one_byte_string_resource_check_cached_data_invariants_for_cxx(i0: usize) -> usize {
    ExternalOneByteStringResource::check_cached_data_invariants(i0 as *const ExternalOneByteStringResource);
    0
}

pub unsafe fn string_get_external_string_resource_base_slow_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::get_external_string_resource_base_slow(
        i0 as *const v8_primitive::String,
        i1 as *mut StringEncoding,
    );
    r as usize
}

pub unsafe fn string_get_external_string_resource_slow_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::get_external_string_resource_slow(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn string_get_external_one_byte_string_resource_slow_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::String::get_external_one_byte_string_resource_slow(i0 as *const v8_primitive::String);
    r as usize
}

pub unsafe fn symbol_description_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::description(i0 as *const v8_primitive::Symbol, i1 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn private_name_for_cxx(i0: usize) -> usize {
    let r = Private::name(i0 as *const Private);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn number_value_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Number::value(i0 as *const v8_primitive::Number);
    r.to_bits() as usize
}

pub unsafe fn boolean_value_for_cxx(i0: usize) -> usize {
    let r = Boolean::value(i0 as *const Boolean);
    r as usize
}

pub unsafe fn integer_value_for_cxx(i0: usize) -> usize {
    let r = Integer::value(i0 as *const Integer);
    r as usize
}

pub unsafe fn int32_value_for_cxx(i0: usize) -> usize {
    let r = Int32::value(i0 as *const Int32);
    r as usize
}

pub unsafe fn uint32_value_for_cxx(i0: usize) -> usize {
    let r = Uint32::value(i0 as *const Uint32);
    r as usize
}

pub unsafe fn object_internal_field_count_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::internal_field_count(i0 as *const v8_object::Object);
    r as usize
}

pub unsafe fn object_slow_get_internal_field_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::slow_get_internal_field(i0 as *mut v8_object::Object, i1 as i32);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn object_set_internal_field_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_object::Object::set_internal_field(
        i0 as *mut v8_object::Object,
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
        i0 as *mut v8_object::Object,
        i1 as *mut v8_isolate::Isolate,
        i2 as i32,
        i3 as u16,
    );
    r as usize
}

pub unsafe fn object_slow_get_aligned_pointer_from_internal_field_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::slow_get_aligned_pointer_from_internal_field(
        i0 as *mut v8_object::Object,
        i1 as i32,
        i2 as u16,
    );
    r as usize
}

pub unsafe fn object_slow_get_pointer_from_internal_field_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_object::Object::slow_get_pointer_from_internal_field(
        i0 as *mut v8_object::Object,
        i1 as *mut v8_isolate::Isolate,
        i2 as i32,
        i3 as CppHeapPointerTag,
    );
    r as usize
}

pub unsafe fn object_set_aligned_pointer_in_internal_field_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_object::Object::set_aligned_pointer_in_internal_field(
        i0 as *mut v8_object::Object,
        i1 as i32,
        i2 as *mut rt::c_void,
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
        i0 as *mut v8_object::Object,
        i1 as i32,
        i2 as *mut rt::c_void,
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn object_unwrap_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::unwrap_usize(
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        rt::from_c_words::<CppHeapPointerTagRange, 1>([i2]),
    );
    r as usize
}

pub unsafe fn object_wrap_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_object::Object::wrap_usize(
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        i2 as CppHeapPointerTag,
        i3 as *mut rt::c_void,
    );
    0
}

pub unsafe fn object_wrap_global_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_object::Object::wrap_global(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const Local<v8_object::Object>,
        i2 as *mut ObjectWrappable,
        i3 as CppHeapPointerTag,
    );
    0
}

pub unsafe fn object_check_global_wrappable_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_object::Object::check_global_wrappable(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const Local<v8_object::Object>,
        rt::from_c_words::<CppHeapPointerTagRange, 1>([i2]),
    );
    r as usize
}

pub unsafe fn v8_initialize_platform_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::initialize_platform(i0 as *mut Platform);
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
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side pointer compression is %s while on V8 side it's %s.".as_ptr(), rt::va!(if embedder_pointer_compression { c"ENABLED".as_ptr() } else { c"DISABLED".as_ptr() }, c"ENABLED".as_ptr()));
        }
        let embedder_smi_value_size: i32 = if (build_config & Self::_31_BIT_SMIS as i32) != 0 { 31 } else { 32 };
        if embedder_smi_value_size != SMI_VALUE_SIZE {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side Smi value size is %d while on V8 side it's %d.".as_ptr(), rt::va!(embedder_smi_value_size, SMI_VALUE_SIZE));
        }
        let embedder_sandbox = (build_config & Self::SANDBOX as i32) != 0;
        if embedder_sandbox != true {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side sandbox is %s while on V8 side it's %s.".as_ptr(), rt::va!(if embedder_sandbox { c"ENABLED".as_ptr() } else { c"DISABLED".as_ptr() }, c"ENABLED".as_ptr()));
        }
        let embedder_target_os_is_android = (build_config & Self::TARGET_OS_IS_ANDROID as i32) != 0;
        let v8_target_os_is_android = false;
        if embedder_target_os_is_android != v8_target_os_is_android {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side target OS is %s while on V8 side it's %s.".as_ptr(), rt::va!(if embedder_target_os_is_android { c"Android".as_ptr() } else { c"not Android".as_ptr() }, if v8_target_os_is_android { c"Android".as_ptr() } else { c"not Android".as_ptr() }));
        }
        let embedder_enable_checks = (build_config & Self::ENABLE_CHECKS as i32) != 0;
        let v8_enable_checks = false;
        if embedder_enable_checks != v8_enable_checks {
            v8_fatal(c"Embedder-vs-V8 build configuration mismatch. On embedder side V8_ENABLE_CHECKS is %s while on V8 side it's %s.".as_ptr(), rt::va!(if embedder_enable_checks { c"ENABLED".as_ptr() } else { c"DISABLED".as_ptr() }, if v8_enable_checks { c"ENABLED".as_ptr() } else { c"DISABLED".as_ptr() }));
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
            initialize_process(((**(object as *const *const PlatformVtable)).get_page_allocator)(object), 0);
        }
        true
    }
}

pub unsafe fn v8_initialize_for_cxx(i0: usize) -> usize {
    let r = v8_initialization::V8::initialize_with_build_config(i0 as i32);
    r as usize
}

pub unsafe fn try_handle_web_assembly_trap_posix_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_handle_web_assembly_trap_posix(i0 as i32, i1 as *mut siginfo_t, i2 as *mut rt::c_void);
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
    info: *mut siginfo_t,
    context: *mut rt::c_void,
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
        *G_OOM_ERROR_CALLBACK.p() = oom_error_callback;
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
    SharedMemoryStatistics::construct(i0 as *mut SharedMemoryStatistics);
    0
}

pub unsafe fn heap_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapStatistics::construct(i0 as *mut HeapStatistics);
    0
}

pub unsafe fn heap_space_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapSpaceStatistics::construct(i0 as *mut HeapSpaceStatistics);
    0
}

pub unsafe fn heap_object_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapObjectStatistics::construct(i0 as *mut HeapObjectStatistics);
    0
}

pub unsafe fn heap_code_statistics_construct_for_cxx(i0: usize) -> usize {
    HeapCodeStatistics::construct(i0 as *mut HeapCodeStatistics);
    0
}

pub unsafe fn v8_initialize_icu_for_cxx(i0: usize) -> usize {
    let r = v8_initialization::V8::initialize_icu(i0 as *const i8);
    r as usize
}

pub unsafe fn v8_initialize_icu_default_location_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_initialization::V8::initialize_icu_default_location(i0 as *const i8, i1 as *const i8);
    r as usize
}

pub unsafe fn v8_initialize_external_startup_data_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::initialize_external_startup_data(i0 as *const i8);
    0
}

pub unsafe fn v8_initialize_external_startup_data_from_file_for_cxx(i0: usize) -> usize {
    v8_initialization::V8::initialize_external_startup_data_from_file(i0 as *const i8);
    0
}

pub unsafe fn v8_get_version_for_cxx() -> usize {
    let r = v8_initialization::V8::get_version();
    r as usize
}

pub unsafe fn v8_get_sandbox_address_space_for_cxx() -> usize {
    let r = v8_initialization::V8::get_sandbox_address_space();
    r as usize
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
    v8_initialization::V8::get_shared_memory_statistics(i0 as *mut SharedMemoryStatistics);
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
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut ExtensionConfiguration,
        rt::from_c_words::<MaybeLocal<ObjectTemplate>, 1>([i2]),
        rt::from_c_words::<MaybeLocal<Value>, 1>([i3]),
        rt::from_c_words::<DeserializeInternalFieldsCallback, 2>([i4, i5]),
        s0 as *mut MicrotaskQueue,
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
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        rt::from_c_words::<DeserializeInternalFieldsCallback, 2>([i2, i3]),
        i4 as *mut ExtensionConfiguration,
        rt::from_c_words::<MaybeLocal<Value>, 1>([i5]),
        s0 as *mut MicrotaskQueue,
        rt::from_c_words::<DeserializeContextDataCallback, 2>([s1, s2]),
        rt::from_c_words::<DeserializeAPIWrapperCallback, 2>([s3, s4]),
    );
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn context_new_remote_context_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Context::new_remote_context(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<ObjectTemplate>, 1>([i1]),
        rt::from_c_words::<MaybeLocal<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn context_set_security_token_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_security_token(i0 as *mut Context, rt::from_c_words::<Local<Value>, 1>([i1]));
    0
}

pub unsafe fn context_use_default_security_token_for_cxx(i0: usize) -> usize {
    Context::use_default_security_token(i0 as *mut Context);
    0
}

pub unsafe fn context_get_security_token_for_cxx(i0: usize) -> usize {
    let r = Context::get_security_token(i0 as *mut Context);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

impl ObjectVisitorDeepFreezer {
    #[inline]
    pub unsafe fn freeze_embedder_object_and_visit_children(this: *mut Self, obj: DirectHandle<JSObject>) -> bool {
        rt::scoped!(
            LocalVector<v8_object::Object>,
            children = LocalVector::<v8_object::Object>::new((*this).isolate as *mut v8_isolate::Isolate)
        );
        if !((**((*this).delegate as *const *const DeepFreezeDelegateVtable)).freeze_embedder_object_and_get_children)(
            (*this).delegate,
            rt::same_bytes(Utils::to_local_js_object(obj)),
            &raw mut children,
        ) {
            return false;
        }
        let mut begin = LocalVector::<v8_object::Object>::begin(&raw mut children);
        let end = LocalVector::<v8_object::Object>::end(&raw mut children);
        while !WrappedIteratorObjectLocalUnchecked::eq(&raw const begin, &raw const end) {
            let child = *begin.deref();
            if !Self::visit_object(this, Utils::open_direct_handle::<v8_object::Object, JSReceiver>(child).deref().base)
            {
                return false;
            }
            WrappedIteratorObjectLocalUnchecked::inc(&raw mut begin);
        }
        true
    }
}

pub unsafe fn context_deep_freeze_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::deep_freeze(i0 as *mut Context, i1 as *mut DeepFreezeDelegate);
    let w_r = rt::c_words::<MaybeVoid, 1>(r);
    w_r[0]
}

pub unsafe fn context_get_microtask_queue_for_cxx(i0: usize) -> usize {
    let r = Context::get_microtask_queue(i0 as *mut Context);
    r as usize
}

pub unsafe fn context_set_microtask_queue_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_microtask_queue(i0 as *mut Context, i1 as *mut MicrotaskQueue);
    0
}

pub unsafe fn context_global_for_cxx(i0: usize) -> usize {
    let r = Context::global(i0 as *mut Context);
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn context_detach_global_for_cxx(i0: usize) -> usize {
    Context::detach_global(i0 as *mut Context);
    0
}

pub unsafe fn context_get_extras_binding_object_for_cxx(i0: usize) -> usize {
    let r = Context::get_extras_binding_object(i0 as *mut Context);
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn context_allow_code_generation_from_strings_for_cxx(i0: usize, i1: usize) -> usize {
    Context::allow_code_generation_from_strings(i0 as *mut Context, i1 as u8 != 0);
    0
}

pub unsafe fn context_is_code_generation_from_strings_allowed_for_cxx(i0: usize) -> usize {
    let r = Context::is_code_generation_from_strings_allowed(i0 as *const Context);
    r as usize
}

pub unsafe fn context_set_error_message_for_code_generation_from_strings_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_error_message_for_code_generation_from_strings(
        i0 as *mut Context,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn context_set_error_message_for_wasm_code_generation_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_error_message_for_wasm_code_generation(
        i0 as *mut Context,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    0
}

pub unsafe fn context_set_abort_script_execution_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_abort_script_execution(
        i0 as *mut Context,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>>(i1),
    );
    0
}

impl Context {
    pub unsafe fn set_abort_script_execution(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>,
    ) {
        let context = Utils::open_direct_handle_context(this);
        let i_isolate = Isolate::Current();
        if callback.is_none() {
            contexts::Context::set_script_execution_callback(
                context.arrow().arrow().arrow() as *mut contexts::Context,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
            );
        } else {
            let foreign = from_c_data(i_isolate, callback);
            contexts::Context::set_script_execution_callback(
                context.arrow().arrow().arrow() as *mut contexts::Context,
                foreign.deref_2().base,
            );
        }
    }
}

pub unsafe fn context_set_temporal_host_system_utc_epoch_nanoseconds_callback_for_cxx(i0: usize, i1: usize) -> usize {
    Context::set_temporal_host_system_utc_epoch_nanoseconds_callback(
        i0 as *mut Context,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize) -> isize>>(i1),
    );
    0
}

impl Context {
    pub unsafe fn set_temporal_host_system_utc_epoch_nanoseconds_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize) -> isize>,
    ) {
        let context = Utils::open_direct_handle_context(this);
        let i_isolate = Isolate::Current();
        if callback.is_none() {
            contexts::Context::set_temporal_get_epoch_nanoseconds_callback(
                context.arrow().arrow().arrow() as *mut contexts::Context,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
            );
        } else {
            let foreign = from_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(i_isolate, callback);
            contexts::Context::set_temporal_get_epoch_nanoseconds_callback(
                context.arrow().arrow().arrow() as *mut contexts::Context,
                foreign.deref_2().base,
            );
        }
    }
}

pub unsafe fn context_set_promise_hooks_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    Context::set_promise_hooks(
        i0 as *mut Context,
        rt::from_c_words::<Local<Function>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
        rt::from_c_words::<Local<Function>, 1>([i3]),
        rt::from_c_words::<Local<Function>, 1>([i4]),
    );
    0
}

pub unsafe fn context_has_template_literal_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::has_template_literal_object(i0 as *mut Context, rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn recorder_get_context_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Recorder::get_context(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<RecorderContextId, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn recorder_get_context_id_for_cxx(i0: usize) -> usize {
    let r = Recorder::get_context_id(rt::from_c_words::<Local<Context>, 1>([i0]));
    let w_r = rt::c_words::<RecorderContextId, 1>(r);
    w_r[0]
}

pub unsafe fn long_task_stats_get_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<LongTaskStats, 32>(i0 as *mut LongTaskStats, LongTaskStats::get(i1 as *mut v8_isolate::Isolate));
    i0
}

pub unsafe fn context_get_data_from_snapshot_once_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Context::get_data_from_snapshot_once(i0 as *mut Context, i1 as usize);
    r as usize
}

pub unsafe fn object_template_new_instance_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ObjectTemplate::new_instance(i0 as *mut ObjectTemplate, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn object_template_check_cast_for_cxx(i0: usize) -> usize {
    ObjectTemplate::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn dictionary_template_check_cast_for_cxx(i0: usize) -> usize {
    DictionaryTemplate::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn function_template_check_cast_for_cxx(i0: usize) -> usize {
    FunctionTemplate::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn signature_check_cast_for_cxx(i0: usize) -> usize {
    Signature::check_cast(i0 as *mut Data);
    0
}

pub unsafe fn function_template_get_function_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FunctionTemplate::get_function(i0 as *mut FunctionTemplate, rt::from_c_words::<Local<Context>, 1>([i1]));
    let w_r = rt::c_words::<MaybeLocal<Function>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_new_remote_instance_for_cxx(i0: usize) -> usize {
    let r = FunctionTemplate::new_remote_instance(i0 as *mut FunctionTemplate);
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn function_template_has_instance_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FunctionTemplate::has_instance(i0 as *mut FunctionTemplate, rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn function_template_is_leaf_template_for_api_object_for_cxx(i0: usize, i1: usize) -> usize {
    let r = FunctionTemplate::is_leaf_template_for_api_object(
        i0 as *const FunctionTemplate,
        rt::from_c_words::<Local<Value>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn object_template_seal_and_prepare_for_promotion_to_read_only_for_cxx(i0: usize) -> usize {
    ObjectTemplate::seal_and_prepare_for_promotion_to_read_only(i0 as *mut ObjectTemplate);
    0
}

pub unsafe fn function_template_seal_and_prepare_for_promotion_to_read_only_for_cxx(i0: usize) -> usize {
    FunctionTemplate::seal_and_prepare_for_promotion_to_read_only(i0 as *mut FunctionTemplate);
    0
}

pub unsafe fn external_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = External::make(i0 as *mut v8_isolate::Isolate, i1 as *mut rt::c_void, i2 as u16);
    let w_r = rt::c_words::<Local<External>, 1>(r);
    w_r[0]
}

pub unsafe fn external_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = External::value(i0 as *const External, i1 as u16);
    r as usize
}

pub unsafe fn cpp_heap_external_new_impl_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = CppHeapExternal::new_impl(i0 as *mut v8_isolate::Isolate, i1 as *mut rt::c_void, i2 as CppHeapPointerTag);
    let w_r = rt::c_words::<Local<CppHeapExternal>, 1>(r);
    w_r[0]
}

pub unsafe fn cpp_heap_external_value_impl_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = CppHeapExternal::value_impl(
        i0 as *const CppHeapExternal,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<CppHeapPointerTagRange, 1>([i2]),
    );
    r as usize
}

pub unsafe fn string_new_from_utf8_literal_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_utf8_literal_str(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const i8,
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_from_utf8_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_utf8(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const i8,
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_from_one_byte_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_one_byte(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const u8,
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_from_two_byte_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::String::new_from_two_byte(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const u16,
        NewStringType::from_raw(i2 as i32),
        i3 as i32,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_concat_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_primitive::String::concat(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn string_new_external_two_byte_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_primitive::String::new_external_two_byte(i0 as *mut v8_isolate::Isolate, i1 as *mut ExternalStringResource);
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
        v8_isolate: *mut v8_isolate::Isolate,
        resource: *mut ExternalStringResource,
    ) -> MaybeLocal<Self> {
        check!(
            !resource.is_null()
                && !((**(resource as *const *const ExternalStringResourceVtable)).data)(resource).is_null(),
            c"resource && resource->data()"
        );
        // TODO(dcarney): throw a context free exception.
        if ((**(resource as *const *const ExternalStringResourceVtable)).length)(resource) > String::MAX_LENGTH as usize
        {
            return MaybeLocal::new();
        }
        let i_isolate = v8_isolate as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if ((**(resource as *const *const ExternalStringResourceVtable)).length)(resource) > 0 {
            let string = DirectHandle::<String>::from_handle(
                Factory::new_external_string_from_two_byte(Isolate::factory(i_isolate), resource).to_handle_checked(),
            );
            MaybeLocal::<Self>::from_local(Utils::to_local_string(string))
        } else {
            // The resource isn't going to be used, free it immediately.
            ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
                resource as *mut ExternalStringResourceBase,
                v8_isolate,
            );
            ((**(resource as *const *const ExternalStringResourceBaseVtable)).dispose)(
                resource as *mut ExternalStringResourceBase,
            );
            MaybeLocal::<Self>::from_local(Utils::to_local::<InternalizedString, Self>(
                FactoryBase::<Factory>::empty_string(Isolate::factory(i_isolate) as *mut FactoryBase<Factory>),
            ))
        }
    }
}

pub unsafe fn string_new_external_one_byte_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::new_external_one_byte(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut ExternalOneByteStringResource,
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
        v8_isolate: *mut v8_isolate::Isolate,
        resource: *mut ExternalOneByteStringResource,
    ) -> MaybeLocal<Self> {
        check_not_null!(resource, c"(resource) != nullptr");
        // TODO(dcarney): throw a context free exception.
        if ((**(resource as *const *const ExternalOneByteStringResourceVtable)).length)(resource)
            > String::MAX_LENGTH as usize
        {
            return MaybeLocal::new();
        }
        let i_isolate = v8_isolate as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        if ((**(resource as *const *const ExternalOneByteStringResourceVtable)).length)(resource) == 0 {
            // The resource isn't going to be used, free it immediately.
            ((**(resource as *const *const ExternalStringResourceBaseVtable)).unaccount)(
                resource as *mut ExternalStringResourceBase,
                v8_isolate,
            );
            ((**(resource as *const *const ExternalStringResourceBaseVtable)).dispose)(
                resource as *mut ExternalStringResourceBase,
            );
            return MaybeLocal::from_local(Utils::to_local::<InternalizedString, Self>(
                FactoryBase::<Factory>::empty_string(Isolate::factory(i_isolate) as *mut FactoryBase<Factory>),
            ));
        }
        check_not_null!(
            ((**(resource as *const *const ExternalOneByteStringResourceVtable)).data)(resource),
            c"(resource->data()) != nullptr"
        );
        let string = DirectHandle::<String>::from_handle(
            Factory::new_external_string_from_one_byte(Isolate::factory(i_isolate), resource).to_handle_checked(),
        );
        MaybeLocal::from_local(Utils::to_local_string(string))
    }
}

pub unsafe fn string_make_external_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::make_external(i0 as *mut v8_primitive::String, i1 as *mut ExternalStringResource);
    r as usize
}

pub unsafe fn string_make_external_for_cxx_isolate(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_primitive::String::make_external_isolate(
        i0 as *mut v8_primitive::String,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut ExternalStringResource,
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
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        resource: *mut ExternalStringResource,
    ) -> bool {
        let i_isolate = isolate as *mut Isolate;
        let mut obj = Utils::open_direct_handle_string(this);
        if is_thin_string_heap_object(obj.deref().base) {
            obj = DirectHandle::<String>::from_direct_handle_internalized_string(direct_handle_tagged::<
                Tagged<InternalizedString>,
                InternalizedString,
            >(
                ThinString::actual(cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(obj.deref()).arrow()),
                i_isolate,
            ));
        }
        if !String::supports_externalization(obj.arrow().arrow().arrow(), StringEncoding::TWO_BYTE_ENCODING) {
            return false;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        check!(
            !resource.is_null()
                && !((**(resource as *const *const ExternalStringResourceVtable)).data)(resource).is_null(),
            c"resource && resource->data()"
        );
        let result = String::make_external(i_isolate, obj, resource);
        result
    }
}

pub unsafe fn string_make_external_for_cxx_external_one_byte_string_resource(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::make_external_external_one_byte_string_resource(
        i0 as *mut v8_primitive::String,
        i1 as *mut ExternalOneByteStringResource,
    );
    r as usize
}

pub unsafe fn string_make_external_for_cxx_isolate_external_one_byte_string_resource(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = v8_primitive::String::make_external_isolate_external_one_byte_string_resource(
        i0 as *mut v8_primitive::String,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut ExternalOneByteStringResource,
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
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        resource: *mut ExternalOneByteStringResource,
    ) -> bool {
        let i_isolate = isolate as *mut Isolate;
        let mut obj = Utils::open_direct_handle_string(this);
        if is_thin_string_heap_object(obj.deref().base) {
            obj = DirectHandle::<String>::from_direct_handle_internalized_string(direct_handle_tagged::<
                Tagged<InternalizedString>,
                InternalizedString,
            >(
                ThinString::actual(cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(obj.deref()).arrow()),
                i_isolate,
            ));
        }
        if !String::supports_externalization(obj.arrow().arrow().arrow(), StringEncoding::ONE_BYTE_ENCODING) {
            return false;
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        check!(
            !resource.is_null()
                && !((**(resource as *const *const ExternalOneByteStringResourceVtable)).data)(resource).is_null(),
            c"resource && resource->data()"
        );
        let result = String::make_external_external_one_byte_string_resource(i_isolate, obj, resource);
        result
    }
}

pub unsafe fn string_can_make_external_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_primitive::String::can_make_external(i0 as *const v8_primitive::String, StringEncoding::from_raw(i1 as u32));
    r as usize
}

pub unsafe fn string_string_equals_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::String::string_equals(
        i0 as *const v8_primitive::String,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn object_make_for_cxx(i0: usize) -> usize {
    let r = v8_object::Object::make(i0 as *mut v8_isolate::Isolate);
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
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Value>, 1>([i1]),
        i2 as *mut Local<v8_primitive::Name>,
        i3 as *mut Local<Value>,
        i4 as usize,
    );
    let w_r = rt::c_words::<Local<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn number_object_make_for_cxx(i0: usize, f0: usize) -> usize {
    let r = NumberObject::make(i0 as *mut v8_isolate::Isolate, f64::from_bits(f0 as u64));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn number_object_value_of_for_cxx(i0: usize) -> usize {
    let r = NumberObject::value_of(i0 as *const NumberObject);
    r.to_bits() as usize
}

pub unsafe fn bigint_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = BigIntObject::make(i0 as *mut v8_isolate::Isolate, i1 as isize);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_object_value_of_for_cxx(i0: usize) -> usize {
    let r = BigIntObject::value_of(i0 as *const BigIntObject);
    let w_r = rt::c_words::<Local<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn boolean_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = BooleanObject::make(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn boolean_object_value_of_for_cxx(i0: usize) -> usize {
    let r = BooleanObject::value_of(i0 as *const BooleanObject);
    r as usize
}

pub unsafe fn string_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        StringObject::make(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn string_object_value_of_for_cxx(i0: usize) -> usize {
    let r = StringObject::value_of(i0 as *const StringObject);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_object_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        SymbolObject::make(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<v8_primitive::Symbol>, 1>([i1]));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_object_value_of_for_cxx(i0: usize) -> usize {
    let r = SymbolObject::value_of(i0 as *const SymbolObject);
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
    let r = Date::value_of(i0 as *const Date);
    r.to_bits() as usize
}

pub unsafe fn date_to_iso_string_for_cxx(i0: usize) -> usize {
    let r = Date::to_iso_string(i0 as *const Date);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn date_to_utc_string_for_cxx(i0: usize) -> usize {
    let r = Date::to_utc_string(i0 as *const Date);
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
    let r = RegExp::get_source(i0 as *const RegExp);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_get_flags_for_cxx(i0: usize) -> usize {
    let r = RegExp::get_flags(i0 as *const RegExp);
    r as usize
}

pub unsafe fn regexp_exec_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = RegExp::exec_(
        i0 as *mut RegExp,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_object::Object>, 1>(r);
    w_r[0]
}

pub unsafe fn regexp_exec_v2_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = RegExp::exec_v2(
        i0 as *mut RegExp,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn array_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Array::make(i0 as *mut v8_isolate::Isolate, i1 as i32);
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn array_make_for_cxx_value(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Array::make_value(i0 as *mut v8_isolate::Isolate, i1 as *mut Local<Value>, i2 as usize);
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
        next_value_callback: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage) -> usize>,
    ) -> MaybeLocal<Self> {
        rt::object!(api_scope = PrepareForExecutionScope::construct(context, RuntimeCallCounterId::API_Array_New));
        let i_isolate = PrepareForExecutionScope::i_isolate(api_scope);
        let factory = Isolate::factory(i_isolate);
        let len = length as u32;
        let backing = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut value = Local::<Value>::new();
        for i in 0..len {
            let maybe_value = function_8_2::<unsafe extern "C" fn(*const __policy_storage) -> usize>::call::<
                MaybeLocal<Value>,
            >(next_value_callback);
            // The embedder may signal to abort creation on exception via an empty
            // local.
            if !MaybeLocal::<Value>::to_local(&raw const maybe_value, &raw mut value) {
                check!(Isolate::has_exception(i_isolate), c"i_isolate->has_exception()");
                return MaybeLocal::new();
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                backing.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Utils::open_direct_handle_data(Local::<Value>::deref(&raw const value) as *const Data).deref_object(),
                DEFAULT_MODE,
            );
        }
        MaybeLocal::from_local(EnterV8InternalScope::<InternalEscapableScope, false>::escape::<Self>(
            api_scope as *mut EnterV8InternalScope<InternalEscapableScope, false>,
            Utils::to_local::<JSArray, Self>(Factory::new_js_array_with_elements_u32(
                factory,
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(backing),
                ElementsKind::PACKED_ELEMENTS,
                len,
                AllocationType::Young,
            )),
        ))
    }
}

pub unsafe fn array_make_for_cxx_context(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Array::make_context(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as usize,
        i2 as *mut function_8_2<unsafe extern "C" fn(*const __policy_storage) -> usize>,
    );
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn array_length_for_cxx(i0: usize) -> usize {
    let r = Array::length(i0 as *const Array);
    r as usize
}

pub unsafe fn fast_iterate_array(
    array: DirectHandle<JSArray>,
    isolate: *mut Isolate,
    callback: Option<unsafe extern "C" fn(u32, usize, *mut rt::c_void) -> i32>,
    callback_data: *mut rt::c_void,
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
    match JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject) {
        ElementsKind::PACKED_SMI_ELEMENTS
        | ElementsKind::PACKED_ELEMENTS
        | ElementsKind::PACKED_FROZEN_ELEMENTS
        | ElementsKind::PACKED_SEALED_ELEMENTS
        | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS => {
            let elements = DirectHandle::<FixedArray>::with_object(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                    array.arrow().arrow().arrow() as *const JSObject,
                )),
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
                        let element = DirectHandle::<Object>::with_object_object(
                            <TaggedArrayBase<FixedArray, Object>>::get(
                                elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            ),
                            isolate,
                        );
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(element)),
                            callback_data,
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
            let elements = DirectHandle::<FixedArray>::with_object(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                    array.arrow().arrow().arrow() as *const JSObject,
                )),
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
                        let element = DirectHandle::<Object>::with_object_object(
                            <TaggedArrayBase<FixedArray, Object>>::get(
                                elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            ),
                            isolate,
                        );
                        let value: DirectHandle<Object> = if is_the_hole_object(element.deref_object()) {
                            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            ))
                        } else {
                            element
                        };
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data,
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
            let elements = DirectHandle::<FixedDoubleArray>::with_object(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                ),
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
                        let value: DirectHandle<Object> =
                            if FixedDoubleArray::is_the_hole(elements.arrow().arrow().arrow(), i) {
                                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                ))
                            } else if FixedDoubleArray::is_undefined(elements.arrow().arrow().arrow(), i) {
                                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                ))
                            } else {
                                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                    FixedDoubleArray::get_scalar(elements.arrow().arrow().arrow(), i),
                                ))
                            };
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            i,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data,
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
            let dict = DirectHandle::<NumberDictionary>::with_object(
                JSObject::element_dictionary(array.arrow().arrow().arrow() as *const JSObject),
                isolate,
            );
            let roots = ReadOnlyRoots::from_isolate(isolate);
            vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::reserve(
                &raw mut sorted,
                HashTableBase::number_of_elements(dict.arrow().arrow().arrow() as *const HashTableBase) as usize,
            );
            let mut range = HashTableBase::iterate_entries(dict.arrow().arrow().arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                'next: {
                    let mut i = InternalIndex::deref(&raw mut begin);
                    let key = HashTable::<NumberDictionary, NumberDictionaryShape>::key_at(
                        dict.arrow().arrow().arrow() as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                        i,
                    );
                    if !HashTable::<NumberDictionary, NumberDictionaryShape>::is_key(roots, key) {
                        break 'next;
                    }
                    let index: u32 = rt::f64_to_u32(Object::number_value(cast::<
                        TaggedObject,
                        TaggedUnion<Number, TaggedObject>,
                        Number,
                        Object,
                    >(key)));
                    vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::push_back_move(
                        &raw mut sorted,
                        FastIterateArrayEntry { index, entry: i },
                    );
                }
                InternalIndex::inc(&raw mut begin);
            }
            sort_with_comp_fast_iterate_array_entry(
                vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::begin_mut(&raw mut sorted),
                vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::end_mut(&raw mut sorted),
                |a: FastIterateArrayEntry, b: FastIterateArrayEntry| a.index < b.index,
            );
            let mut i: usize = 0;
            let mut should_exit =
                !(i < vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::size(&raw const sorted));
            let mut for_with_handle_limit = i.wrapping_add(1024);
            while !should_exit && {
                should_exit = true;
                true
            } {
                {
                    let _loop_scope = rt::scoped(HandleScope::new(isolate));
                    while i < vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::size(&raw const sorted)
                        && (i < for_with_handle_limit || {
                            should_exit = false;
                            false
                        })
                    {
                        let entry = vector::<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>::index_mut(
                            &raw mut sorted,
                            i,
                        ) as *const FastIterateArrayEntry;
                        let value = DirectHandle::<Object>::with_object_object(
                            Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at::<
                                { NumberDictionary::ENTRY_VALUE_INDEX },
                            >(
                                dict.arrow().arrow().arrow()
                                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                                (*entry).entry,
                            ),
                            isolate,
                        );
                        let result = CallbackResult::from_raw(rt::known(callback)(
                            (*entry).index,
                            rt::same_bytes(Utils::to_local_object(value)),
                            callback_data,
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

pub unsafe fn array_iterate_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Array::iterate(
        i0 as *mut Array,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::fn_from_word::<Option<unsafe extern "C" fn(u32, usize, *mut rt::c_void) -> i32>>(i2),
        i3 as *mut rt::c_void,
    );
    let w_r = rt::c_words::<MaybeVoid, 1>(r);
    w_r[0]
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
        this: *mut Self,
        context: Local<Context>,
        callback: Option<unsafe extern "C" fn(u32, usize, *mut rt::c_void) -> i32>,
        callback_data: *mut rt::c_void,
    ) -> MaybeVoid {
        let array = Utils::open_direct_handle_array(this);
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
            let mut element = DirectHandle::<Object>::new();
            if !JSReceiver::get_element(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_array(array), i)
                .to_handle_direct_handle(&raw mut element)
            {
                return MaybeVoid::new();
            }
            let result = CallbackResult::from_raw(rt::known(callback)(
                i,
                rt::same_bytes(Utils::to_local_object(element)),
                callback_data,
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

pub unsafe fn typecheck_witness_construct_for_cxx(i0: usize, i1: usize) -> usize {
    TypecheckWitness::construct(i0 as *mut TypecheckWitness, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn typecheck_witness_update_for_cxx(i0: usize, i1: usize) -> usize {
    TypecheckWitness::update(i0 as *mut TypecheckWitness, rt::from_c_words::<Local<Value>, 1>([i1]));
    0
}

pub unsafe fn map_make_for_cxx(i0: usize) -> usize {
    let r = Map::make(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Map>, 1>(r);
    w_r[0]
}

pub unsafe fn map_size_for_cxx(i0: usize) -> usize {
    let r = Map::size(i0 as *const Map);
    r as usize
}

pub unsafe fn map_clear_for_cxx(i0: usize) -> usize {
    Map::clear(i0 as *mut Map);
    0
}

pub unsafe fn map_get_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::get(
        i0 as *mut Map,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn map_set_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Map::set(
        i0 as *mut Map,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
        rt::from_c_words::<Local<Value>, 1>([i3]),
    );
    let w_r = rt::c_words::<MaybeLocal<Map>, 1>(r);
    w_r[0]
}

pub unsafe fn map_has_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::has(
        i0 as *mut Map,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn map_delete_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::delete(
        i0 as *mut Map,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn map_get_for_cxx_value(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Map::get_value(i0 as *const Map, rt::from_c_words::<Local<Value>, 1>([i1]), i2 as *mut bool);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn map_as_array_for_cxx(i0: usize) -> usize {
    let r = Map::as_array(i0 as *const Map);
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn set_make_for_cxx(i0: usize) -> usize {
    let r = Set::make(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Set>, 1>(r);
    w_r[0]
}

pub unsafe fn set_size_for_cxx(i0: usize) -> usize {
    let r = Set::size(i0 as *const Set);
    r as usize
}

pub unsafe fn set_clear_for_cxx(i0: usize) -> usize {
    Set::clear(i0 as *mut Set);
    0
}

pub unsafe fn set_add_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Set::add(
        i0 as *mut Set,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Set>, 1>(r);
    w_r[0]
}

pub unsafe fn set_has_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Set::has(
        i0 as *mut Set,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn set_delete_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Set::delete(
        i0 as *mut Set,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn set_as_array_for_cxx(i0: usize) -> usize {
    let r = Set::as_array(i0 as *const Set);
    let w_r = rt::c_words::<Local<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_make_for_cxx(i0: usize) -> usize {
    let r = PromiseResolver::make(rt::from_c_words::<Local<Context>, 1>([i0]));
    let w_r = rt::c_words::<MaybeLocal<PromiseResolver>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_get_promise_for_cxx(i0: usize) -> usize {
    let r = PromiseResolver::get_promise(i0 as *mut PromiseResolver);
    let w_r = rt::c_words::<Local<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_resolve_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = PromiseResolver::resolve(
        i0 as *mut PromiseResolver,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn resolver_reject_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = PromiseResolver::reject(
        i0 as *mut PromiseResolver,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_catch_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Promise::catch(
        i0 as *mut Promise,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_then_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Promise::then(
        i0 as *mut Promise,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_then_for_cxx_with_on_rejected(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = Promise::then_with_on_rejected(
        i0 as *mut Promise,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<Function>, 1>([i2]),
        rt::from_c_words::<Local<Function>, 1>([i3]),
    );
    let w_r = rt::c_words::<MaybeLocal<Promise>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_has_handler_for_cxx(i0: usize) -> usize {
    let r = Promise::has_handler(i0 as *const Promise);
    r as usize
}

pub unsafe fn promise_result_for_cxx(i0: usize) -> usize {
    let r = Promise::result(i0 as *mut Promise);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn promise_state_for_cxx(i0: usize) -> usize {
    let r = Promise::state(i0 as *mut Promise);
    let w_r = rt::c_words::<PromiseState, 1>(r);
    w_r[0]
}

pub unsafe fn promise_mark_as_handled_for_cxx(i0: usize) -> usize {
    Promise::mark_as_handled(i0 as *mut Promise);
    0
}

pub unsafe fn promise_mark_as_silent_for_cxx(i0: usize) -> usize {
    Promise::mark_as_silent(i0 as *mut Promise);
    0
}

pub unsafe fn proxy_get_target_for_cxx(i0: usize) -> usize {
    let r = Proxy::get_target(i0 as *mut Proxy);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn proxy_get_handler_for_cxx(i0: usize) -> usize {
    let r = Proxy::get_handler(i0 as *mut Proxy);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn proxy_is_revoked_for_cxx(i0: usize) -> usize {
    let r = Proxy::is_revoked(i0 as *const Proxy);
    r as usize
}

pub unsafe fn proxy_revoke_for_cxx(i0: usize) -> usize {
    Proxy::revoke(i0 as *mut Proxy);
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
        i0 as *mut CompiledWasmModule,
        rt::from_c_words::<shared_ptr<NativeModule>, 2>([i1, i2]),
        i3 as *mut string,
    );
    0
}

pub unsafe fn compiled_wasm_module_serialize_for_cxx(i0: usize, i1: usize) -> usize {
    CompiledWasmModule::serialize(i0 as *mut OwnedBuffer, i1 as *mut CompiledWasmModule);
    i0
}

impl CompiledWasmModule {
    /// Serialize the compiled module. The serialized data does not include the
    /// wire bytes.
    pub unsafe fn serialize(ret: *mut OwnedBuffer, this: *mut Self) {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC9075.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8.wasm".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC9075.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"wasm.SerializeModule".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"wasm.SerializeModule".as_ptr(),
                h,
            );
        }
        rt::object!(wasm_serializer = WasmSerializer::construct((*this).native_module.get()));
        let buffer_size = WasmSerializer::get_serialized_native_module_size(wasm_serializer);
        let mut buffer = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::new_for_overwrite(&raw mut buffer, buffer_size);
        let _buffer = rt::guard(&raw mut buffer);
        if !WasmSerializer::serialize_native_module(
            wasm_serializer,
            Vector::<u8>::from_span(<UniqueArray<u8>>::as_span(&raw const buffer)),
        ) {
            *ret = OwnedBuffer::new();
            return;
        }
        *ret = {
            OwnedBuffer::with_buffer(
                UniquePtrArray_2::<[u8; 0], *const u8>::from_u8(
                    &mut rt::scoped(<UniqueArray<u8>>::release_data(&raw mut buffer)).0,
                ),
                buffer_size,
            )
        };
    }
}

pub unsafe fn compiled_wasm_module_get_wire_bytes_ref_for_cxx(i0: usize) -> [usize; 2] {
    let r = CompiledWasmModule::get_wire_bytes_ref(i0 as *mut CompiledWasmModule);
    rt::c_words::<span<u8, *const u8>, 2>(r)
}

pub unsafe fn wasm_memory_object_buffer_for_cxx(i0: usize) -> usize {
    let r = v8_wasm::WasmMemoryObject::buffer(i0 as *mut v8_wasm::WasmMemoryObject);
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_memory_object_get_buffer_for_cxx(i0: usize) -> usize {
    let r = v8_wasm::WasmMemoryObject::get_buffer(i0 as *mut v8_wasm::WasmMemoryObject);
    let w_r = rt::c_words::<Local<ArrayBufferBase>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_module_object_get_compiled_module_for_cxx(i0: usize, i1: usize) -> usize {
    v8_wasm::WasmModuleObject::get_compiled_module(i0 as *mut CompiledWasmModule, i1 as *mut v8_wasm::WasmModuleObject);
    i0
}

pub unsafe fn wasm_module_object_from_compiled_module_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_wasm::WasmModuleObject::from_compiled_module(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const CompiledWasmModule,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_module_object_compile_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_wasm::WasmModuleObject::compile(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<span<u8, *const u8>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_module_object_compile_for_cxx_with_options(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_wasm::WasmModuleObject::compile_with_options(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<span<u8, *const u8>, 2>([i1, i2]),
        i3 as *const WasmModuleObjectCompileOptions,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_wasm::WasmModuleObject>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_memory_map_descriptor_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = WasmMemoryMapDescriptor::make(i0 as *mut v8_isolate::Isolate, i1 as i32);
    let w_r = rt::c_words::<Local<WasmMemoryMapDescriptor>, 1>(r);
    w_r[0]
}

pub unsafe fn wasm_memory_map_descriptor_map_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = WasmMemoryMapDescriptor::map(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_object::Object>, 1>([i1]),
        rt::from_c_words::<Local<v8_wasm::WasmMemoryObject>, 1>([i2]),
        i3 as usize,
    );
    r as usize
}

pub unsafe fn wasm_memory_map_descriptor_unmap_for_cxx(i0: usize, i1: usize) -> usize {
    let r = WasmMemoryMapDescriptor::unmap(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_object::Object>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn allocator_new_default_allocator_for_cxx() -> usize {
    let r = v8_array_buffer::ArrayBufferAllocator::new_default_allocator();
    r as usize
}

pub unsafe fn array_buffer_base_is_shared_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_shared(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_base_is_detachable_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_detachable(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_base_was_detached_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::was_detached(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_base_is_immutable_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::is_immutable(i0 as *const ArrayBufferBase);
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
        i0 as *const ArrayBufferBase,
        i1 as usize,
        i2 as usize,
        rt::from_c_words::<Local<ArrayBufferBase>, 1>([i3]),
        i4 as usize,
    );
    r as usize
}

pub unsafe fn array_buffer_detach_for_cxx_with_key(i0: usize, i1: usize) -> usize {
    let r = ArrayBuffer::detach_with_key(i0 as *mut ArrayBuffer, rt::from_c_words::<Local<Value>, 1>([i1]));
    let w_r = rt::c_words::<Maybe<bool>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_detach_for_cxx(i0: usize) -> usize {
    ArrayBuffer::detach(i0 as *mut ArrayBuffer);
    0
}

pub unsafe fn array_buffer_set_detach_key_for_cxx(i0: usize, i1: usize) -> usize {
    ArrayBuffer::set_detach_key(i0 as *mut ArrayBuffer, rt::from_c_words::<Local<Value>, 1>([i1]));
    0
}

pub unsafe fn array_buffer_base_byte_length_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::byte_length(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_base_max_byte_length_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferBase::max_byte_length(i0 as *const ArrayBufferBase);
    r as usize
}

pub unsafe fn array_buffer_maybe_new_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBuffer::maybe_new(
        i0 as *mut v8_isolate::Isolate,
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
        isolate: *mut v8_isolate::Isolate,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> MaybeLocal<Self> {
        let i_isolate = isolate as *mut Isolate;
        let object = Isolate::array_buffer_allocator(i_isolate) as *const v8_array_buffer::ArrayBufferAllocator;
        let max: usize =
            ((**(object as *const *const v8_array_buffer::ArrayBufferAllocatorVtable)).max_allocation_size)(object);
        if byte_length > max {
            return MaybeLocal::new();
        }
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let result =
            MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(Factory::new_js_array_buffer_and_backing_store(
                Isolate::factory(i_isolate),
                byte_length,
                get_initialized_flag(initialization_mode),
                AllocationType::Young,
            ));
        let mut array_buffer = DirectHandle::<JSArrayBuffer>::new();
        if !result.to_handle(&raw mut array_buffer) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_unshared(array_buffer))
    }
}

pub unsafe fn array_buffer_make_for_cxx_usize(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBuffer::make_usize(
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBuffer::make(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<shared_ptr<v8_array_buffer::BackingStore>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_new_backing_store_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ArrayBuffer::new_backing_store(
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
        BackingStoreOnFailureMode::from_raw(i3 as i32),
    );
    let w_r =
        rt::c_words::<unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_group_sandbox_contains_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::IsolateGroup::sandbox_contains(i0 as *const v8_isolate::IsolateGroup, i1 as *mut rt::c_void);
    r as usize
}

pub unsafe fn isolate_group_get_sandbox_address_space_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::IsolateGroup::get_sandbox_address_space(i0 as *mut v8_isolate::IsolateGroup);
    r as usize
}

pub unsafe fn isolate_group_set_in_sandbox_allocator_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::IsolateGroup::set_in_sandbox_allocator(
        i0 as *mut v8_isolate::IsolateGroup,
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
        data: *mut rt::c_void,
        byte_length: usize,
        deleter: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: *mut rt::c_void,
    ) -> unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>> {
        let _cmp = cmp_le_impl_usize(byte_length, JSArrayBuffer::MAX_BYTE_LENGTH);
        rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        Utils::api_check(data.is_null() || Sandbox::contains_void(Sandbox::current(), data), c"v8_ArrayBuffer_NewBackingStore".as_ptr(), c"When the V8 Sandbox is enabled, ArrayBuffer backing stores must be allocated inside the sandbox address space. Please use an appropriate ArrayBuffer::Allocator to allocate these buffers, or disable the sandbox.".as_ptr());
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr::<unique_ptr<BackingStore, default_delete<BackingStore>>, BackingStore>(&mut rt::scoped(BackingStore::wrap_allocation(data, byte_length, deleter, deleter_data, SharedFlag::new(false))).0));
        unique_ptr::with_p(unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::release(
            &raw mut backing_store,
        ) as *mut v8_array_buffer::BackingStore)
    }
}

pub unsafe fn array_buffer_new_backing_store_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = ArrayBuffer::new_backing_store_void(
        i0 as *mut rt::c_void,
        i1 as usize,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>>(i2),
        i3 as *mut rt::c_void,
    );
    let w_r =
        rt::c_words::<unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_new_resizable_backing_store_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ArrayBuffer::new_resizable_backing_store(i0 as usize, i1 as usize);
    let w_r =
        rt::c_words::<unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_view_buffer_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::buffer(i0 as *mut ArrayBufferView);
    let w_r = rt::c_words::<Local<ArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_view_get_buffer_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::get_buffer(i0 as *mut ArrayBufferView);
    let w_r = rt::c_words::<Local<ArrayBufferBase>, 1>(r);
    w_r[0]
}

pub unsafe fn array_buffer_view_copy_contents_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = ArrayBufferView::copy_contents(i0 as *mut ArrayBufferView, i1 as *mut rt::c_void, i2 as usize);
    r as usize
}

pub unsafe fn array_buffer_view_get_contents_for_cxx(i0: usize, i1: usize, i2: usize) -> [usize; 2] {
    let r = ArrayBufferView::get_contents(i0 as *mut ArrayBufferView, rt::from_c_words::<span<u8>, 2>([i1, i2]));
    rt::c_words::<span<u8>, 2>(r)
}

pub unsafe fn array_buffer_view_has_buffer_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::has_buffer(i0 as *const ArrayBufferView);
    r as usize
}

pub unsafe fn array_buffer_view_byte_offset_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::byte_offset(i0 as *mut ArrayBufferView);
    r as usize
}

pub unsafe fn array_buffer_view_byte_length_for_cxx(i0: usize) -> usize {
    let r = ArrayBufferView::byte_length(i0 as *mut ArrayBufferView);
    r as usize
}

pub unsafe fn typed_array_length_for_cxx(i0: usize) -> usize {
    let r = TypedArray::length(i0 as *mut TypedArray);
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
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<Local<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_maybe_new_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SharedArrayBuffer::maybe_new(
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
    );
    let w_r = rt::c_words::<MaybeLocal<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = SharedArrayBuffer::make(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<shared_ptr<v8_array_buffer::BackingStore>, 2>([i1, i2]),
    );
    let w_r = rt::c_words::<Local<SharedArrayBuffer>, 1>(r);
    w_r[0]
}

pub unsafe fn shared_array_buffer_new_backing_store_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = SharedArrayBuffer::new_backing_store(
        i0 as *mut v8_isolate::Isolate,
        i1 as usize,
        BackingStoreInitializationMode::from_raw(i2 as i32),
        BackingStoreOnFailureMode::from_raw(i3 as i32),
    );
    let w_r =
        rt::c_words::<unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>>, 1>(r);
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
        data: *mut rt::c_void,
        byte_length: usize,
        deleter: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: *mut rt::c_void,
    ) -> unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>> {
        let _cmp = cmp_le_impl_usize(byte_length, JSArrayBuffer::MAX_BYTE_LENGTH);
        rt::check!(_cmp, v8_fatal, c"byte_length <= i::JSArrayBuffer::kMaxByteLength");
        rt::scoped!(unique_ptr<BackingStoreBase, default_delete<BackingStoreBase>>, backing_store = unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::from_unique_ptr::<unique_ptr<BackingStore, default_delete<BackingStore>>, BackingStore>(&mut rt::scoped(BackingStore::wrap_allocation(data, byte_length, deleter, deleter_data, SharedFlag::new(true))).0));
        unique_ptr::with_p(unique_ptr::<BackingStoreBase, default_delete<BackingStoreBase>>::release(
            &raw mut backing_store,
        ) as *mut v8_array_buffer::BackingStore)
    }
}

pub unsafe fn shared_array_buffer_new_backing_store_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = SharedArrayBuffer::new_backing_store_void(
        i0 as *mut rt::c_void,
        i1 as usize,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>>(i2),
        i3 as *mut rt::c_void,
    );
    let w_r =
        rt::c_words::<unique_ptr<v8_array_buffer::BackingStore, default_delete<v8_array_buffer::BackingStore>>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::make(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_for_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::for_(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_for_api_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Symbol::for_api(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_async_dispose_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_async_dispose(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_async_iterator_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_async_iterator(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_dispose_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_dispose(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_has_instance_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_has_instance(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_is_concat_spreadable_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_is_concat_spreadable(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_iterator_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_iterator(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_match_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_match(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_replace_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_replace(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_search_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_search(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_split_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_split(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_to_primitive_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_to_primitive(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_to_string_tag_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_to_string_tag(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn symbol_get_unscopables_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::Symbol::get_unscopables(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<v8_primitive::Symbol>, 1>(r);
    w_r[0]
}

pub unsafe fn private_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Private::make(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]));
    let w_r = rt::c_words::<Local<Private>, 1>(r);
    w_r[0]
}

pub unsafe fn private_for_api_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Private::for_api(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]));
    let w_r = rt::c_words::<Local<Private>, 1>(r);
    w_r[0]
}

pub unsafe fn number_new_from_int32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Number::new_from_int32(i0 as *mut v8_isolate::Isolate, i1 as i32);
    let w_r = rt::c_words::<Local<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn number_new_from_uint32_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::Number::new_from_uint32(i0 as *mut v8_isolate::Isolate, i1 as u32);
    let w_r = rt::c_words::<Local<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn number_make_for_cxx(i0: usize, f0: usize) -> usize {
    let r = v8_primitive::Number::make_f64(i0 as *mut v8_isolate::Isolate, f64::from_bits(f0 as u64));
    let w_r = rt::c_words::<Local<v8_primitive::Number>, 1>(r);
    w_r[0]
}

pub unsafe fn integer_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Integer::make(i0 as *mut v8_isolate::Isolate, i1 as i32);
    let w_r = rt::c_words::<Local<Integer>, 1>(r);
    w_r[0]
}

pub unsafe fn integer_new_from_unsigned_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Integer::new_from_unsigned(i0 as *mut v8_isolate::Isolate, i1 as u32);
    let w_r = rt::c_words::<Local<Integer>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::make(i0 as *mut v8_isolate::Isolate, i1 as isize);
    let w_r = rt::c_words::<Local<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_new_from_unsigned_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::new_from_unsigned(i0 as *mut v8_isolate::Isolate, i1 as usize);
    let w_r = rt::c_words::<Local<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_new_from_words_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = v8_primitive::BigInt::new_from_words(
        rt::from_c_words::<Local<Context>, 1>([i0]),
        i1 as i32,
        i2 as i32,
        i3 as *const usize,
    );
    let w_r = rt::c_words::<MaybeLocal<v8_primitive::BigInt>, 1>(r);
    w_r[0]
}

pub unsafe fn bigint_uint64_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::uint64_value(i0 as *const v8_primitive::BigInt, i1 as *mut bool);
    r as usize
}

pub unsafe fn bigint_int64_value_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_primitive::BigInt::int64_value(i0 as *const v8_primitive::BigInt, i1 as *mut bool);
    r as usize
}

pub unsafe fn bigint_word_count_for_cxx(i0: usize) -> usize {
    let r = v8_primitive::BigInt::word_count(i0 as *const v8_primitive::BigInt);
    r as usize
}

pub unsafe fn bigint_to_words_array_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_primitive::BigInt::to_words_array(
        i0 as *const v8_primitive::BigInt,
        i1 as *mut i32,
        i2 as *mut i32,
        i3 as *mut usize,
    );
    0
}

pub unsafe fn isolate_adjust_amount_of_external_allocated_memory_impl_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::adjust_amount_of_external_allocated_memory_impl(
        i0 as *mut v8_isolate::Isolate,
        i1 as isize,
    );
    r as usize
}

pub unsafe fn isolate_retry_custom_allocate_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::retry_custom_allocate(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut function_8_2<unsafe extern "C" fn(*const __policy_storage) -> bool>,
    );
    r as usize
}

impl v8_isolate::Isolate {
    /// This triggers garbage collections until either `allocate` succeeds, or
    /// until v8 gives up and triggers an OOM error.
    pub unsafe fn retry_custom_allocate(
        this: *mut Self,
        allocate: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage) -> bool>,
    ) -> bool {
        let heap = Isolate::heap_mut(this as *mut Isolate);
        HeapAllocator::retry_custom_allocate(
            Heap::allocator(heap),
            FunctionRef::<unsafe fn(usize) -> bool>::new::<RetryCustomAllocateClosure>(&RetryCustomAllocateClosure {
                allocate,
            }),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RetryCustomAllocateClosure {
    pub allocate: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage) -> bool>,
}

impl RetryCustomAllocateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage) -> bool>::call::<bool>((*this).allocate)
    }
}

pub unsafe fn isolate_group_construct_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::IsolateGroup::construct(i0 as *mut v8_isolate::IsolateGroup, i1 as *mut *mut IsolateGroup);
    0
}

pub unsafe fn isolate_group_construct_copy_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::IsolateGroup::construct_copy(
        i0 as *mut v8_isolate::IsolateGroup,
        i1 as *const v8_isolate::IsolateGroup,
    );
    0
}

pub unsafe fn isolate_group_assign_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_isolate::IsolateGroup::assign(i0 as *mut v8_isolate::IsolateGroup, i1 as *const v8_isolate::IsolateGroup);
    r as usize
}

pub unsafe fn isolate_group_destroy_for_cxx(i0: usize) -> usize {
    v8_isolate::IsolateGroup::destroy(i0 as *mut v8_isolate::IsolateGroup);
    0
}

pub unsafe fn isolate_group_get_default_for_cxx(i0: usize) -> usize {
    v8_isolate::IsolateGroup::get_default(i0 as *mut v8_isolate::IsolateGroup);
    i0
}

pub unsafe fn isolate_group_can_create_new_groups_for_cxx() -> usize {
    let r = v8_isolate::IsolateGroup::can_create_new_groups();
    r as usize
}

pub unsafe fn isolate_group_create_for_cxx(i0: usize) -> usize {
    v8_isolate::IsolateGroup::create(i0 as *mut v8_isolate::IsolateGroup);
    i0
}

pub unsafe fn isolate_group_construct_move_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::IsolateGroup::construct_move(i0 as *mut v8_isolate::IsolateGroup, i1 as *mut v8_isolate::IsolateGroup);
    0
}

pub unsafe fn isolate_group_assign_move_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_isolate::IsolateGroup::assign_move(i0 as *mut v8_isolate::IsolateGroup, i1 as *mut v8_isolate::IsolateGroup);
    r as usize
}

pub unsafe fn isolate_get_heap_profiler_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_profiler(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_set_idle_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_idle(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_get_array_buffer_allocator_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_array_buffer_allocator(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_in_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::in_context(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_clear_kept_objects_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::clear_kept_objects(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_get_current_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_current_context(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_entered_or_microtask_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_entered_or_microtask_context(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_incumbent_context_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_incumbent_context(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Context>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_current_host_defined_options_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_current_host_defined_options(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<MaybeLocal<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_throw_error_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::throw_error_string(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_throw_exception_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_isolate::Isolate::throw_exception(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<Value>, 1>([i1]));
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_has_pending_exception_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::has_pending_exception(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_add_gc_prologue_callback_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_isolate::Isolate::add_gc_prologue_callback_void(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        i2 as *mut rt::c_void,
        i3 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc add_gc_prologue_callback(GCCallback, GCType)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn add_gc_prologue_callback_void(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCType,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::add_gc_prologue_callback(Isolate::heap_mut(i_isolate), callback, gc_type, data);
    }
}

pub unsafe fn isolate_remove_gc_prologue_callback_for_cxx_with_data(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_gc_prologue_callback_with_data(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc add_gc_prologue_callback(GCCallback)
    ///
    /// \param data Additional data that was used to install the callback.
    pub unsafe fn remove_gc_prologue_callback_with_data(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::remove_gc_prologue_callback(Isolate::heap_mut(i_isolate), callback, data);
    }
}

pub unsafe fn isolate_add_gc_epilogue_callback_for_cxx_void(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    v8_isolate::Isolate::add_gc_epilogue_callback_void(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        i2 as *mut rt::c_void,
        i3 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc add_gc_epilogue_callback(GCCallback, GCType)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn add_gc_epilogue_callback_void(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCType,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::add_gc_epilogue_callback(Isolate::heap_mut(i_isolate), callback, gc_type, data);
    }
}

pub unsafe fn isolate_remove_gc_epilogue_callback_for_cxx_with_data(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_gc_epilogue_callback_with_data(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        >(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc remove_gc_epilogue_callback(GCCallback)
    ///
    /// \param data Additional data that was used to install the callback.
    pub unsafe fn remove_gc_epilogue_callback_with_data(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::remove_gc_epilogue_callback(Isolate::heap_mut(i_isolate), callback, data);
    }
}

pub unsafe extern "C" fn call_gc_callback_without_data_c(
    p0: *mut v8_isolate::Isolate,
    p1: GCType,
    p2: GCCallbackFlags,
    p3: *mut rt::c_void,
) {
    call_gc_callback_without_data(p0, p1, p2, p3)
}

pub unsafe fn call_gc_callback_without_data(
    v8_isolate: *mut v8_isolate::Isolate,
    type_: GCType,
    flags: GCCallbackFlags,
    data: *mut rt::c_void,
) {
    rt::known(
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(
            data as usize,
        ),
    )(v8_isolate, type_, flags);
}

pub unsafe fn isolate_add_gc_prologue_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_gc_prologue_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
        i2 as GCType,
    );
    0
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
        gc_type: GCType,
    ) {
        let data = rt::fn_address(callback) as *mut rt::c_void;
        Self::add_gc_prologue_callback_void(this, Some(call_gc_callback_without_data_c), data, gc_type);
    }
}

pub unsafe fn isolate_remove_gc_prologue_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_gc_prologue_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This function removes a callback which was added by
    /// `add_gc_prologue_callback`.
    ///
    /// \param callback the callback to remove.
    pub unsafe fn remove_gc_prologue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
    ) {
        let data = rt::fn_address(callback) as *mut rt::c_void;
        Self::remove_gc_prologue_callback_with_data(this, Some(call_gc_callback_without_data_c), data);
    }
}

pub unsafe fn isolate_add_gc_epilogue_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_gc_epilogue_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
        i2 as GCType,
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to receive a notification after a
    /// garbage collection.
    ///
    /// \copydetails add_gc_prologue_callback(GCCallback, GCType)
    pub unsafe fn add_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
        gc_type: GCType,
    ) {
        let data = rt::fn_address(callback) as *mut rt::c_void;
        Self::add_gc_epilogue_callback_void(this, Some(call_gc_callback_without_data_c), data, gc_type);
    }
}

pub unsafe fn isolate_remove_gc_epilogue_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_gc_epilogue_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This function removes a callback which was added by
    /// `add_gc_epilogue_callback`.
    ///
    /// \param callback the callback to remove.
    pub unsafe fn remove_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, GCType, GCCallbackFlags)>,
    ) {
        let data = rt::fn_address(callback) as *mut rt::c_void;
        Self::remove_gc_epilogue_callback_with_data(this, Some(call_gc_callback_without_data_c), data);
    }
}

pub unsafe fn isolate_set_embedder_roots_handler_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_embedder_roots_handler(i0 as *mut v8_isolate::Isolate, i1 as *mut EmbedderRootsHandler);
    0
}

pub unsafe fn isolate_get_cpp_heap_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_cpp_heap(i0 as *const v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_set_release_cpp_heap_callback_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_release_cpp_heap_callback_for_testing(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Sets a callback on the isolate that gets called when the CppHeap gets
    /// detached. The callback can then either take ownership of the CppHeap, or
    /// the CppHeap gets deallocated.
    pub unsafe fn set_release_cpp_heap_callback_for_testing(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_release_cpp_heap_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_get_externally_allocated_memory_in_bytes_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_get_externally_allocated_memory_in_bytes_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn() -> usize>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback that tells V8 how much memory is currently allocated
    /// externally of the V8 heap. Ideally this memory is somehow connected to V8
    /// objects and may get freed-up when the corresponding V8 objects get
    /// collected by a V8 garbage collection.
    pub unsafe fn set_get_externally_allocated_memory_in_bytes_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn() -> usize>,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::set_get_externally_allocated_memory_in_bytes_callback(Isolate::heap_mut(i_isolate), callback);
    }
}

pub unsafe fn isolate_terminate_execution_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::terminate_execution(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_is_execution_terminating_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_execution_terminating(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_cancel_terminate_execution_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::cancel_terminate_execution(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_request_interrupt_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::request_interrupt(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>(i1),
        i2 as *mut rt::c_void,
    );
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::request_interrupt(i_isolate, callback, data);
    }
}

pub unsafe fn isolate_has_pending_background_tasks_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::has_pending_background_tasks(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_request_garbage_collection_for_testing_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::request_garbage_collection_for_testing(
        i0 as *mut v8_isolate::Isolate,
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
        i0 as *mut v8_isolate::Isolate,
        GarbageCollectionType::from_raw(i1 as u32),
        EmbedderStackState::from_raw(i2 as i32),
    );
    0
}

pub unsafe fn isolate_get_current_for_cxx() -> usize {
    let r = v8_isolate::Isolate::get_current();
    r as usize
}

pub unsafe fn isolate_try_get_current_for_cxx() -> usize {
    let r = v8_isolate::Isolate::try_get_current();
    r as usize
}

pub unsafe fn isolate_is_current_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_current(i0 as *const v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_allocate_for_cxx() -> usize {
    let r = v8_isolate::Isolate::allocate();
    r as usize
}

pub unsafe fn isolate_allocate_for_cxx_with_group(i0: usize) -> usize {
    let r = v8_isolate::Isolate::allocate_with_group(i0 as *const v8_isolate::IsolateGroup);
    r as usize
}

pub unsafe fn isolate_get_group_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::get_group(i0 as *mut v8_isolate::IsolateGroup, i1 as *const v8_isolate::Isolate);
    i0
}

pub unsafe fn create_params_construct_for_cxx(i0: usize) -> usize {
    CreateParams::construct(i0 as *mut CreateParams);
    0
}

pub unsafe fn create_params_destroy_for_cxx(i0: usize) -> usize {
    CreateParams::destroy(i0 as *mut CreateParams);
    0
}

pub unsafe fn isolate_initialize_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::initialize(i0 as *mut v8_isolate::Isolate, i1 as *const CreateParams);
    0
}

impl v8_isolate::Isolate {
    /// Initialize an Isolate previously allocated by Isolate::Allocate().
    /// This is separate so that tests can provide a different |isolate|.
    pub unsafe fn initialize(v8_isolate: *mut Self, params: *const CreateParams) {
        let i_isolate = v8_isolate as *mut Isolate;
        {
            rt::scoped!(
                shared_ptr<v8_array_buffer::ArrayBufferAllocator>,
                allocator = <shared_ptr<v8_array_buffer::ArrayBufferAllocator>>::new_copy(
                    (*params).array_buffer_allocator_shared
                )
            );
            if allocator.to_bool() {
                check!(
                    (*params).array_buffer_allocator.is_null() || (*params).array_buffer_allocator == allocator.get(),
                    c"params.array_buffer_allocator == nullptr || params.array_buffer_allocator == allocator.get()"
                );
                Isolate::set_array_buffer_allocator(i_isolate, allocator.get());
                Isolate::set_array_buffer_allocator_shared(
                    i_isolate,
                    <shared_ptr<v8_array_buffer::ArrayBufferAllocator>>::new_move(&raw mut allocator),
                );
            } else {
                check_not_null!((*params).array_buffer_allocator, c"(params.array_buffer_allocator) != nullptr");
                Isolate::set_array_buffer_allocator(i_isolate, (*params).array_buffer_allocator);
            }
        }
        if !(*params).snapshot_blob.is_null() {
            Isolate::set_snapshot_blob(i_isolate, (*params).snapshot_blob);
        } else {
            Isolate::set_snapshot_blob(i_isolate, Snapshot::default_snapshot_blob());
        }
        if (*params).fatal_error_callback.is_some() {
            Self::set_fatal_error_handler(v8_isolate, (*params).fatal_error_callback);
        }
        if (*params).oom_error_callback.is_some() {
            Self::set_oom_error_handler(v8_isolate, (*params).oom_error_callback);
        }
        if (*params).counter_lookup_callback.is_some() {
            Self::set_counter_function(v8_isolate, (*params).counter_lookup_callback);
        }
        if (*params).create_histogram_callback.is_some() {
            Self::set_create_histogram_function(v8_isolate, (*params).create_histogram_callback);
        }
        if (*params).add_histogram_sample_callback.is_some() {
            Self::set_add_histogram_sample_function(v8_isolate, (*params).add_histogram_sample_callback);
        }
        Isolate::set_api_external_references(i_isolate, (*params).external_references);
        Isolate::set_allow_atomics_wait(i_isolate, (*params).allow_atomics_wait);
        let mut cpp_heap = (*params).cpp_heap;
        if cpp_heap.is_null() {
            cpp_heap = unique_ptr::<CppHeap, default_delete<CppHeap>>::release(
                &mut rt::scoped(CppHeap::create(
                    V8::get_current_platform(),
                    &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
                ))
                .0,
            );
        }
        Heap::configure_heap(Isolate::heap_mut(i_isolate), &raw const (*params).constraints, cpp_heap);
        if !ResourceConstraints::stack_limit(&raw const (*params).constraints).is_null() {
            let limit = ResourceConstraints::stack_limit(&raw const (*params).constraints) as usize;
            StackGuard::set_stack_limit(Isolate::stack_guard(i_isolate), limit);
            Isolate::set_stack_size(i_isolate, Stack::get_stack_start().to_usize().wrapping_sub(limit));
        }
        // TODO(v8:2487): Once we got rid of Isolate::Current(), we can remove this.
        let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
        if Isolate::snapshot_blob(i_isolate).is_null() {
            fatal!(c"V8 snapshot blob was not set during initialization. This can mean that the snapshot blob file is corrupted or missing.");
        }
        if !Snapshot::initialize(i_isolate) {
            // If snapshot data was provided and we failed to deserialize it must
            // have been corrupted.
            fatal!(c"Failed to deserialize the V8 snapshot blob. This can mean that the snapshot blob file is corrupted or missing.");
        }
        // Set up code event handlers. Needs to be after i::Snapshot::Initialize
        // because that is where we add the isolate to WasmEngine.
        let code_event_handler = (*params).code_event_handler;
        if code_event_handler.is_some() {
            Self::set_jit_code_event_handler(
                v8_isolate,
                JitCodeEventOptions::JitCodeEventEnumExisting,
                code_event_handler,
            );
        }
        if {
            rt::temp!(t, shared_ptr<TaskRunner>);
            *t.p() = Platform::get_foreground_task_runner(V8::get_current_platform(), v8_isolate);
            let object = (*t.live()).arrow() as *const TaskRunner;
            !((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
        } {
            fatal!(c"The current platform's foreground task runner does not have non-nestable tasks enabled. The embedder must provide one.");
        }
    }
}

pub unsafe fn isolate_make_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::make(i0 as *const CreateParams);
    r as usize
}

pub unsafe fn isolate_make_for_cxx_isolate_group(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::make_isolate_group(i0 as *const v8_isolate::IsolateGroup, i1 as *const CreateParams);
    r as usize
}

pub unsafe fn isolate_dispose_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::dispose(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_deinitialize_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::deinitialize(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_free_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::free(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_dump_and_reset_stats_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::dump_and_reset_stats(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_discard_thread_specific_metadata_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::discard_thread_specific_metadata(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_enter_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::enter(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_exit_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::exit(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_set_abort_on_uncaught_exception_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_abort_on_uncaught_exception_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_abort_on_uncaught_exception_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_abort_on_uncaught_exception_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_host_import_module_dynamically_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_import_module_dynamically_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming dynamic
    /// import() language feature to load modules.
    pub unsafe fn set_host_import_module_dynamically_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_host_import_module_dynamically_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_host_import_module_with_phase_dynamically_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_import_module_with_phase_dynamically_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize, usize, i32, usize) -> usize>>(i1),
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize, usize, i32, usize) -> usize>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_host_import_module_with_phase_dynamically_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_host_initialize_import_meta_object_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_initialize_import_meta_object_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming import.meta
    /// language feature to retrieve host-defined meta data for a module.
    pub unsafe fn set_host_initialize_import_meta_object_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_host_initialize_import_meta_object_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_host_create_shadow_realm_context_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_host_create_shadow_realm_context_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize) -> usize>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called by the upcoming ShadowRealm
    /// construction language feature to retrieve host created globals.
    pub unsafe fn set_host_create_shadow_realm_context_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize) -> usize>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_host_create_shadow_realm_context_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_prepare_stack_trace_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_prepare_stack_trace_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, usize) -> usize>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// This specifies the callback called when the stack property of Error
    /// is accessed.
    pub unsafe fn set_prepare_stack_trace_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, usize) -> usize>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_prepare_stack_trace_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_get_stack_trace_limit_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_stack_trace_limit(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn disallow_javascript_execution_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    DisallowJavascriptExecutionScope::construct(
        i0 as *mut DisallowJavascriptExecutionScope,
        i1 as *mut v8_isolate::Isolate,
        OnFailure::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn disallow_javascript_execution_scope_destroy_for_cxx(i0: usize) -> usize {
    DisallowJavascriptExecutionScope::destroy(i0 as *mut DisallowJavascriptExecutionScope);
    0
}

pub unsafe fn allow_javascript_execution_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    AllowJavascriptExecutionScope::construct(i0 as *mut AllowJavascriptExecutionScope, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn allow_javascript_execution_scope_destroy_for_cxx(i0: usize) -> usize {
    AllowJavascriptExecutionScope::destroy(i0 as *mut AllowJavascriptExecutionScope);
    0
}

pub unsafe fn suppress_microtask_execution_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    SuppressMicrotaskExecutionScope::construct(
        i0 as *mut SuppressMicrotaskExecutionScope,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut MicrotaskQueue,
    );
    0
}

pub unsafe fn suppress_microtask_execution_scope_destroy_for_cxx(i0: usize) -> usize {
    SuppressMicrotaskExecutionScope::destroy(i0 as *mut SuppressMicrotaskExecutionScope);
    0
}

pub unsafe fn isolate_get_data_from_snapshot_once_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::get_data_from_snapshot_once(i0 as *mut v8_isolate::Isolate, i1 as usize);
    r as usize
}

pub unsafe fn isolate_get_continuation_preserved_embedder_data_v2_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_continuation_preserved_embedder_data_v2(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_set_continuation_preserved_embedder_data_v2_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_continuation_preserved_embedder_data_v2(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Data>, 1>([i1]),
    );
    0
}

pub unsafe fn isolate_get_continuation_preserved_embedder_data_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_continuation_preserved_embedder_data(i0 as *mut v8_isolate::Isolate);
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_set_continuation_preserved_embedder_data_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_continuation_preserved_embedder_data(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Data>, 1>([i1]),
    );
    0
}

pub unsafe fn isolate_get_heap_statistics_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::get_heap_statistics(i0 as *mut v8_isolate::Isolate, i1 as *mut HeapStatistics);
    0
}

pub unsafe fn isolate_number_of_heap_spaces_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::number_of_heap_spaces(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_get_heap_space_statistics_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_space_statistics(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut HeapSpaceStatistics,
        i2 as usize,
    );
    r as usize
}

pub unsafe fn isolate_number_of_tracked_heap_object_types_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::number_of_tracked_heap_object_types(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_get_heap_object_statistics_at_last_gc_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_object_statistics_at_last_gc(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut HeapObjectStatistics,
        i2 as usize,
    );
    r as usize
}

pub unsafe fn isolate_get_heap_code_and_metadata_statistics_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::get_heap_code_and_metadata_statistics(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut HeapCodeStatistics,
    );
    r as usize
}

pub unsafe fn isolate_measure_memory_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::measure_memory(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>, 1>([i1]),
        MeasureMemoryExecution::from_raw(i2 as i32),
    );
    r as usize
}

pub unsafe fn measure_memory_delegate_default_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    let r = MeasureMemoryDelegate::default(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        rt::from_c_words::<Local<PromiseResolver>, 1>([i2]),
        MeasureMemoryMode::from_raw(i3 as i32),
    );
    let w_r = rt::c_words::<unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_get_stack_sample_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    v8_isolate::Isolate::get_stack_sample(
        i0 as *mut v8_isolate::Isolate,
        i1 as *const RegisterState,
        i2 as *mut *mut rt::c_void,
        i3 as usize,
        i4 as *mut SampleInfo,
    );
    0
}

pub unsafe fn isolate_adjust_amount_of_external_allocated_memory_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        v8_isolate::Isolate::adjust_amount_of_external_allocated_memory(i0 as *mut v8_isolate::Isolate, i1 as isize);
    r as usize
}

pub unsafe fn isolate_set_event_logger_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_event_logger(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke for logging event.
    pub unsafe fn set_event_logger(this: *mut Self, that: Option<unsafe extern "C" fn(*const i8, i32)>) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_event_logger(i_isolate, that);
    }
}

pub unsafe fn isolate_add_before_call_entered_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::add_before_call_entered_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Adds a callback to notify the host application right before a script
    /// is about to run. If a script re-enters the runtime during executing, the
    /// BeforeCallEnteredCallback is invoked for each re-entrance.
    /// Executing scripts inside the callback will re-trigger the callback.
    pub unsafe fn add_before_call_entered_callback(this: *mut Self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = this as *mut Isolate;
        Isolate::add_before_call_entered_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_remove_before_call_entered_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_before_call_entered_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Removes callback that was installed by add_before_call_entered_callback.
    pub unsafe fn remove_before_call_entered_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::remove_before_call_entered_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_add_call_completed_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::add_call_completed_callback(
        i0 as *mut v8_isolate::Isolate,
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
    pub unsafe fn add_call_completed_callback(this: *mut Self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        if callback.is_none() {
            return;
        }
        let i_isolate = this as *mut Isolate;
        Isolate::add_call_completed_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_remove_call_completed_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_call_completed_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Removes callback that was installed by add_call_completed_callback.
    pub unsafe fn remove_call_completed_callback(this: *mut Self, callback: Option<unsafe extern "C" fn(*mut Self)>) {
        let i_isolate = this as *mut Isolate;
        Isolate::remove_call_completed_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_promise_hook_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_promise_hook(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(i32, usize, usize)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the PromiseHook callback for various promise lifecycle
    /// events.
    pub unsafe fn set_promise_hook(this: *mut Self, hook: Option<unsafe extern "C" fn(i32, usize, usize)>) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_promise_hook(i_isolate, hook);
    }
}

pub unsafe fn isolate_set_promise_reject_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_promise_reject_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(PromiseRejectMessage)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set callback to notify about promise reject with no handler, or
    /// revocation of such a previous notification once the handler is added.
    pub unsafe fn set_promise_reject_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(PromiseRejectMessage)>,
    ) {
        if callback.is_none() {
            return;
        }
        let i_isolate = this as *mut Isolate;
        Isolate::set_promise_reject_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_exception_propagation_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_exception_propagation_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(ExceptionPropagationMessage)>>(i1),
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(ExceptionPropagationMessage)>,
    ) {
        if callback.is_none() {
            return;
        }
        let i_isolate = this as *mut Isolate;
        Isolate::set_exception_propagation_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_perform_microtask_checkpoint_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::perform_microtask_checkpoint(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_enqueue_microtask_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::enqueue_microtask(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Function>, 1>([i1]),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enqueues the callback to the default MicrotaskQueue
    pub unsafe fn enqueue_microtask(this: *mut Self, v8_function: Local<Function>) {
        let i_isolate = this as *mut Isolate;
        let function = Utils::open_direct_handle_function(Local::<Function>::deref(&raw const v8_function));
        let mut handler_context = DirectHandle::<NativeContext>::new();
        if !JSReceiver::get_context_for_microtask(function).to_handle_direct_handle(&raw mut handler_context) {
            handler_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(i_isolate));
        }
        let microtask_queue =
            NativeContext::microtask_queue(handler_context.arrow().arrow().arrow()) as *mut MicrotaskQueue;
        if !microtask_queue.is_null() {
            ((**(microtask_queue as *const *const MicrotaskQueueVtable)).enqueue_microtask)(
                microtask_queue,
                this,
                rt::same_bytes(v8_function),
            );
        }
    }
}

pub unsafe fn isolate_enqueue_microtask_for_cxx_fn(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::enqueue_microtask_fn(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl v8_isolate::Isolate {
    /// Enqueues the callback to the default MicrotaskQueue.
    pub unsafe fn enqueue_microtask_fn(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        microtask_queue::MicrotaskQueue::enqueue_microtask_isolate_fn(
            Isolate::default_microtask_queue(i_isolate),
            this,
            callback,
            data,
        );
    }
}

pub unsafe fn isolate_set_microtasks_policy_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_microtasks_policy(i0 as *mut v8_isolate::Isolate, MicrotasksPolicy::from_raw(i1 as i32));
    0
}

pub unsafe fn isolate_get_microtasks_policy_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_microtasks_policy(i0 as *const v8_isolate::Isolate);
    let w_r = rt::c_words::<MicrotasksPolicy, 1>(r);
    w_r[0]
}

pub unsafe fn isolate_add_microtasks_completed_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_microtasks_completed_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>(i1),
        i2 as *mut rt::c_void,
    );
    0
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        microtask_queue::MicrotaskQueue::add_microtasks_completed_callback(
            Isolate::default_microtask_queue(i_isolate),
            callback,
            data,
        );
    }
}

pub unsafe fn isolate_remove_microtasks_completed_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_microtasks_completed_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl v8_isolate::Isolate {
    /// Removes callback that was installed by add_microtasks_completed_callback.
    pub unsafe fn remove_microtasks_completed_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        microtask_queue::MicrotaskQueue::remove_microtasks_completed_callback(
            Isolate::default_microtask_queue(i_isolate),
            callback,
            data,
        );
    }
}

pub unsafe fn isolate_set_use_counter_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_use_counter_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, u32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Sets a callback for counting the number of times a feature of V8 is used.
    pub unsafe fn set_use_counter_callback(this: *mut Self, callback: Option<unsafe extern "C" fn(*mut Self, u32)>) {
        Isolate::set_use_counter_callback(this as *mut Isolate, callback);
    }
}

pub unsafe fn isolate_set_counter_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_counter_function(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8) -> *mut i32>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for recording
    /// statistics counters.
    pub unsafe fn set_counter_function(this: *mut Self, callback: Option<unsafe extern "C" fn(*const i8) -> *mut i32>) {
        let i_isolate = this as *mut Isolate;
        Counters::reset_counter_function(Isolate::counters(i_isolate), callback);
    }
}

pub unsafe fn isolate_set_create_histogram_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_create_histogram_function(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for recording
    /// histograms. The create_histogram function returns a
    /// histogram which will later be passed to the add_histogram_sample
    /// function.
    pub unsafe fn set_create_histogram_function(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        let i_isolate = this as *mut Isolate;
        Counters::reset_create_histogram_function(Isolate::counters(i_isolate), callback);
    }
}

pub unsafe fn isolate_set_add_histogram_sample_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_add_histogram_sample_function(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_add_histogram_sample_function(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>,
    ) {
        Counters::set_add_histogram_sample_function(Isolate::counters(this as *mut Isolate), callback);
    }
}

pub unsafe fn isolate_set_metrics_recorder_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_metrics_recorder(i0 as *mut v8_isolate::Isolate, i1 as *const shared_ptr<Recorder>);
    0
}

pub unsafe fn isolate_set_add_crash_key_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_add_crash_key_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(i32, *const string)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for recording a
    /// predefined set of data as crash keys to be used in postmortem debugging in
    /// case of a crash.
    pub unsafe fn set_add_crash_key_callback(this: *mut Self, p1: Option<unsafe extern "C" fn(i32, *const string)>) {
        // Deprecated no-op.
    }
}

pub unsafe fn isolate_set_crash_key_string_callbacks_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::set_crash_key_string_callbacks(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>,
        i2 as *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>,
    );
    0
}

impl v8_isolate::Isolate {
    /// Enables the host application to provide a mechanism for allocating a new
    /// crash key and setting/updating values for them.
    pub unsafe fn set_crash_key_string_callbacks(
        this: *mut Self,
        alloc_: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>,
        set: *mut function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_crash_key_string_callbacks(
            i_isolate,
            &mut rt::scoped(function_8_2::<
                unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void,
            >::new_copy(alloc_))
            .0,
            &mut rt::scoped(function_8_2::<
                unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view),
            >::new_copy(set))
            .0,
        );
    }
}

pub unsafe fn isolate_low_memory_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::low_memory_notification(i0 as *mut v8_isolate::Isolate);
    0
}

impl v8_isolate::Isolate {
    /// Optional notification that the system is running low on memory.
    /// V8 uses these notifications to attempt to free memory.
    pub unsafe fn low_memory_notification(this: *mut Self) {
        let i_isolate = this as *mut Isolate;
        {
            rt::object!(
                idle_notification_scope = NestedTimedHistogramScope::construct(
                    Counters::gc_low_memory_notification(Isolate::counters(i_isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC10920.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object, c"v8".as_ptr()
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC10920.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
            if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let h = add_trace_event(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled,
                    c"V8.GCLowMemoryNotification".as_ptr(),
                    std::ptr::null::<i8>(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                ScopedTracer::initialize(
                    &raw mut trace_event_unique_tracer,
                    trace_event_unique_category_group_enabled,
                    c"V8.GCLowMemoryNotification".as_ptr(),
                    h,
                );
            }
            Heap::collect_all_available_garbage(
                Isolate::heap_mut(i_isolate),
                GarbageCollectionReason::LowMemoryNotification,
            );
        }
    }
}

pub unsafe fn isolate_context_disposed_notification_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_isolate::Isolate::context_disposed_notification(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    r as usize
}

pub unsafe fn isolate_context_disposed_notification_for_cxx_context_dependants(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::context_disposed_notification_context_dependants(
        i0 as *mut v8_isolate::Isolate,
        ContextDependants::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_isolate_in_foreground_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::isolate_in_foreground_notification(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_isolate_in_background_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::isolate_in_background_notification(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_set_priority_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_priority(i0 as *mut v8_isolate::Isolate, IsolatePriority::from_raw(i1 as i32));
    0
}

pub unsafe fn isolate_memory_pressure_notification_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::memory_pressure_notification(
        i0 as *mut v8_isolate::Isolate,
        MemoryPressureLevel::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_set_battery_saver_mode_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_battery_saver_mode(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_set_memory_saver_mode_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_memory_saver_mode(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_clear_caches_for_testing_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::clear_caches_for_testing(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_set_is_loading_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_is_loading(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_set_is_input_handling_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_is_input_handling(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_freeze_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::freeze(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_increase_heap_limit_for_debugging_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::increase_heap_limit_for_debugging(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_restore_original_heap_limit_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::restore_original_heap_limit(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_is_heap_limit_increased_for_debugging_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_heap_limit_increased_for_debugging(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_set_jit_code_event_handler_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::set_jit_code_event_handler(
        i0 as *mut v8_isolate::Isolate,
        JitCodeEventOptions::from_raw(i1 as u32),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const JitCodeEvent)>>(i2),
    );
    0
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
        this: *mut Self,
        options: JitCodeEventOptions,
        event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    ) {
        let i_isolate = this as *mut Isolate;
        // Ensure that logging is initialized for our isolate.
        Isolate::initialize_logging_and_counters(i_isolate);
        V8FileLogger::set_code_event_handler(Isolate::v8_file_logger(i_isolate), options as u32, event_handler);
    }
}

pub unsafe fn isolate_set_stack_limit_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_stack_limit(i0 as *mut v8_isolate::Isolate, i1 as usize);
    0
}

pub unsafe fn isolate_get_code_range_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::get_code_range(i0 as *mut v8_isolate::Isolate, i1 as *mut *mut rt::c_void, i2 as *mut usize);
    0
}

pub unsafe fn isolate_get_embedded_code_range_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::get_embedded_code_range(
        i0 as *mut v8_isolate::Isolate,
        i1 as *mut *const rt::c_void,
        i2 as *mut usize,
    );
    0
}

pub unsafe fn isolate_get_js_entry_stubs_for_cxx(i0: usize, i1: usize) -> usize {
    rt::place_part::<JSEntryStubs, 48>(
        i0 as *mut JSEntryStubs,
        v8_isolate::Isolate::get_js_entry_stubs(i1 as *mut v8_isolate::Isolate),
    );
    i0
}

pub unsafe fn isolate_copy_code_pages_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::copy_code_pages(i0 as *mut v8_isolate::Isolate, i1 as usize, i2 as *mut MemoryRange);
    r as usize
}

pub unsafe fn isolate_set_fatal_error_handler_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_fatal_error_handler(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, *const i8)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke in case of fatal errors.
    pub unsafe fn set_fatal_error_handler(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const i8, *const i8)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_exception_behavior(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_modify_code_generation_from_strings_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_modify_code_generation_from_strings_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>>(
            i1,
        ),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke to check if code generation from
    /// strings should be allowed.
    pub unsafe fn set_modify_code_generation_from_strings_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_modify_code_gen_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_dynamic_script_compiled_from_embedder_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_dynamic_script_compiled_from_embedder_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke when a dynamic script (e.g. eval or Function) is
    /// compiled from the embedder without a calling user JavaScript script on the
    /// stack.
    pub unsafe fn set_dynamic_script_compiled_from_embedder_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, i32)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_dynamic_script_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_allow_wasm_code_generation_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_allow_wasm_code_generation_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke to check if wasm code generation should
    /// be allowed.
    pub unsafe fn set_allow_wasm_code_generation_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_allow_wasm_code_gen_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_module_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_module_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Embedder over{ride|load} injection points for wasm APIs. The expectation
    /// is that the embedder sets them at most once.
    pub unsafe fn set_wasm_module_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, usize) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_wasm_module_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_module_callback_for_cxx_2(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_module_callback_2(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_module_callback_2(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_deprecated_wasm_module_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_instance_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_instance_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_instance_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, usize) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_wasm_instance_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_instance_callback_for_cxx_2(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_instance_callback_2(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_instance_callback_2(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_deprecated_wasm_instance_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_streaming_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_streaming_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_streaming_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_wasm_streaming_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_async_resolve_promise_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_async_resolve_promise_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, usize, usize, usize, i32)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_wasm_async_resolve_promise_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_load_source_map_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_load_source_map_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const i8) -> usize>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_load_source_map_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, *const i8) -> usize>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_wasm_load_source_map_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_wasm_custom_descriptors_enabled_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_wasm_custom_descriptors_enabled_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_wasm_custom_descriptors_enabled_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_shared_array_buffer_constructor_enabled_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_shared_array_buffer_constructor_enabled_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    pub unsafe fn set_shared_array_buffer_constructor_enabled_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_sharedarraybuffer_constructor_enabled_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_is_js_api_wrapper_native_error_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_is_js_api_wrapper_native_error_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize) -> bool>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback that checks whether a Error.isError should return true for
    /// a JSApiWrapper object, i.e. whether it represents a native JS error. For
    /// example, in an HTML embedder, DOMExceptions are considered native errors.
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, usize) -> bool>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_is_js_api_wrapper_native_error_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_array_buffer_detach_callback_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_array_buffer_detach_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, usize)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback invoked when an ArrayBuffer wrapping an embedder object
    /// is detached.
    pub unsafe fn set_array_buffer_detach_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Self, usize)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_array_buffer_detach_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_install_conditional_features_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::install_conditional_features(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Context>, 1>([i1]),
    );
    0
}

pub unsafe fn isolate_set_oom_error_handler_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_oom_error_handler(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Set the callback to invoke in case of OOM errors.
    pub unsafe fn set_oom_error_handler(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>,
    ) {
        let data = rt::fn_address(callback) as *mut rt::c_void;
        Self::set_oom_error_handler_with_data(
            this,
            SetOOMErrorHandlerClosure::to_fn(&SetOOMErrorHandlerClosure { _empty: 0 }),
            data,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOOMErrorHandlerClosure {
    pub _empty: u8,
}

impl SetOOMErrorHandlerClosure {
    #[inline]
    pub unsafe fn __invoke(location: *const i8, details: *const OOMDetails, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), location, details, data);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *const i8, p1: *const OOMDetails, p2: *mut rt::c_void) {
        Self::__invoke(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, location: *const i8, details: *const OOMDetails, data: *mut rt::c_void) {
        rt::known(rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>>(data as usize))(
            location, details,
        );
    }
}

pub unsafe fn isolate_set_oom_error_handler_for_cxx_with_data(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::set_oom_error_handler_with_data(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>>(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl v8_isolate::Isolate {
    /// \copydoc set_oom_error_handler(OOMErrorCallback)
    ///
    /// \param data Additional data that should be passed to the callback.
    pub unsafe fn set_oom_error_handler_with_data(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_oom_behavior(i_isolate, callback);
        Isolate::set_oom_callback_data(i_isolate, data);
    }
}

pub unsafe fn isolate_add_near_heap_limit_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::add_near_heap_limit_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl v8_isolate::Isolate {
    /// Add a callback to invoke in case the heap size is close to the heap limit.
    /// If multiple callbacks are added, only the most recently added callback is
    /// invoked.
    pub unsafe fn add_near_heap_limit_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        data: *mut rt::c_void,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::add_near_heap_limit_callback(Isolate::heap_mut(i_isolate), callback, data);
    }
}

pub unsafe fn isolate_remove_near_heap_limit_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_isolate::Isolate::remove_near_heap_limit_callback(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>>(i1),
        i2 as usize,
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
        heap_limit: usize,
    ) {
        let i_isolate = this as *mut Isolate;
        Heap::remove_near_heap_limit_callback(Isolate::heap_mut(i_isolate), callback, heap_limit);
    }
}

pub unsafe fn isolate_automatically_restore_initial_heap_limit_for_cxx(i0: usize, f0: usize) -> usize {
    v8_isolate::Isolate::automatically_restore_initial_heap_limit(
        i0 as *mut v8_isolate::Isolate,
        f64::from_bits(f0 as u64),
    );
    0
}

pub unsafe fn isolate_is_dead_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_dead(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_add_message_listener_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_isolate::Isolate::add_message_listener(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize)>>(i1),
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize)>,
        data: Local<Value>,
    ) -> bool {
        Self::add_message_listener_with_error_level(this, callback, Self::MESSAGE_ERROR as i32, data)
    }
}

pub unsafe fn isolate_add_message_listener_with_error_level_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = v8_isolate::Isolate::add_message_listener_with_error_level(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize)>>(i1),
        i2 as i32,
        rt::from_c_words::<Local<Value>, 1>([i3]),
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
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, usize)>,
        message_levels: i32,
        data: Local<Value>,
    ) -> bool {
        let i_isolate = this as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut list = DirectHandle::<ArrayList>::from_handle(Factory::message_listeners(Isolate::factory(i_isolate)));
        let listener = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            3,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let callback_obj =
            DirectHandle::<Object>::from_direct_handle_smi_union(from_c_data_message_listener_tag(i_isolate, callback));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            listener.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            callback_obj.deref_object(),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            listener.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            1,
            if data.base.base.is_empty() {
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base)
            } else {
                Utils::open_direct_handle_data(Local::<Value>::deref(&raw const data) as *const Data).deref_object()
            },
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            listener.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            2,
            Smi::from_int(message_levels),
        );
        list = ArrayList::add_object(
            i_isolate,
            list,
            DirectHandle::<Object>::from_direct_handle_fixed_array(listener),
            AllocationType::Young,
        );
        Heap::set_message_listeners_2(Isolate::heap_mut(i_isolate), list.deref());
        true
    }
}

pub unsafe fn isolate_remove_message_listeners_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::remove_message_listeners(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, usize)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Remove all message listeners from the specified callback function.
    pub unsafe fn remove_message_listeners(this: *mut Self, callback: Option<unsafe extern "C" fn(usize, usize)>) {
        let i_isolate = this as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let listeners = Heap::message_listeners(Isolate::heap_mut(i_isolate));
        let roots = ReadOnlyRoots::from_isolate(i_isolate);
        let mut i: i32 = 0;
        while i < ArrayList::length(listeners.arrow()) {
            'next: {
                if is_undefined_object(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    listeners.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    i as u32,
                )) {
                    // skip deleted ones
                    break 'next;
                }
                let listener = cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(TaggedArrayBase::<
                    ArrayList,
                    Object,
                    HeapObject,
                >::get(
                    listeners.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    i as u32,
                ));
                let cur_callback = to_c_data_message_listener_tag(
                    i_isolate,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        listener.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        0,
                    ),
                );
                if rt::fn_address(cur_callback) == rt::fn_address(callback) {
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::set_value(
                        listeners.arrow() as *mut TaggedArrayBase<ArrayList, Object, HeapObject>,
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

pub unsafe fn isolate_set_failed_access_check_callback_function_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_failed_access_check_callback_function(
        i0 as *mut v8_isolate::Isolate,
        rt::fn_from_word::<Option<unsafe extern "C" fn(usize, u32, usize)>>(i1),
    );
    0
}

impl v8_isolate::Isolate {
    /// Callback function for reporting failed access checks.
    pub unsafe fn set_failed_access_check_callback_function(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(usize, u32, usize)>,
    ) {
        let i_isolate = this as *mut Isolate;
        Isolate::set_failed_access_check_callback(i_isolate, callback);
    }
}

pub unsafe fn isolate_set_capture_stack_trace_for_uncaught_exceptions_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_isolate::Isolate::set_capture_stack_trace_for_uncaught_exceptions(
        i0 as *mut v8_isolate::Isolate,
        i1 as u8 != 0,
        i2 as i32,
        i3 as StackTraceOptions,
    );
    0
}

pub unsafe fn isolate_is_in_use_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::is_in_use(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn isolate_set_allow_atomics_wait_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::set_allow_atomics_wait(i0 as *mut v8_isolate::Isolate, i1 as u8 != 0);
    0
}

pub unsafe fn isolate_date_time_configuration_change_notification_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::date_time_configuration_change_notification(
        i0 as *mut v8_isolate::Isolate,
        IsolateTimeZoneDetection::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn isolate_locale_configuration_change_notification_for_cxx(i0: usize) -> usize {
    v8_isolate::Isolate::locale_configuration_change_notification(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn isolate_get_default_locale_for_cxx(i0: usize, i1: usize) -> usize {
    v8_isolate::Isolate::get_default_locale(i0 as *mut string, i1 as *mut v8_isolate::Isolate);
    i0
}

pub unsafe fn isolate_validate_and_canonicalize_unicode_locale_id_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    v8_isolate::Isolate::validate_and_canonicalize_unicode_locale_id(
        i0 as *mut Maybe<string>,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<string_view, 2>([i2, i3]),
    );
    i0
}

pub unsafe fn isolate_get_hash_seed_for_cxx(i0: usize) -> usize {
    let r = v8_isolate::Isolate::get_hash_seed(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn object_is_code_like_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_object::Object::is_code_like(i0 as *const v8_object::Object, i1 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn microtask_queue_make_for_cxx(i0: usize, i1: usize) -> usize {
    let r = MicrotaskQueue::make(i0 as *mut v8_isolate::Isolate, MicrotasksPolicy::from_raw(i1 as i32));
    r as usize
}

pub unsafe fn microtasks_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    MicrotasksScope::construct(
        i0 as *mut MicrotasksScope,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        MicrotasksScopeType::from_raw(i2 as u32),
    );
    0
}

pub unsafe fn microtasks_scope_construct_for_cxx_with_v8_isolate(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    MicrotasksScope::construct_with_v8_isolate(
        i0 as *mut MicrotasksScope,
        i1 as *mut v8_isolate::Isolate,
        i2 as *mut MicrotaskQueue,
        MicrotasksScopeType::from_raw(i3 as u32),
    );
    0
}

pub unsafe fn microtasks_scope_destroy_for_cxx(i0: usize) -> usize {
    MicrotasksScope::destroy(i0 as *mut MicrotasksScope);
    0
}

pub unsafe fn microtasks_scope_perform_checkpoint_for_cxx(i0: usize) -> usize {
    MicrotasksScope::perform_checkpoint(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn microtasks_scope_get_current_depth_for_cxx(i0: usize) -> usize {
    let r = MicrotasksScope::get_current_depth(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn microtasks_scope_is_running_microtasks_for_cxx(i0: usize) -> usize {
    let r = MicrotasksScope::is_running_microtasks(i0 as *mut v8_isolate::Isolate);
    r as usize
}

pub unsafe fn utf8_value_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    Utf8Value::construct(
        i0 as *mut Utf8Value,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn utf8_value_destroy_for_cxx(i0: usize) -> usize {
    Utf8Value::destroy(i0 as *mut Utf8Value);
    0
}

pub unsafe fn value_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    StringValue::construct(
        i0 as *mut StringValue,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Value>, 1>([i2]),
    );
    0
}

pub unsafe fn value_destroy_for_cxx(i0: usize) -> usize {
    StringValue::destroy(i0 as *mut StringValue);
    0
}

pub unsafe fn value_view_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ValueView::construct(
        i0 as *mut ValueView,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i2]),
    );
    0
}

pub unsafe fn value_view_destroy_for_cxx(i0: usize) -> usize {
    ValueView::destroy(i0 as *mut ValueView);
    0
}

pub unsafe fn value_view_check_one_byte_for_cxx(i0: usize, i1: usize) -> usize {
    ValueView::check_one_byte(i0 as *const ValueView, i1 as u8 != 0);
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
    let r = Exception::create_message(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<Value>, 1>([i1]));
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
    let r = v8_object::Object::preview_entries(i0 as *mut v8_object::Object, i1 as *mut bool);
    let w_r = rt::c_words::<MaybeLocal<Array>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_function_name_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_function_name(i0 as *const CpuProfileNode);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_function_name_str_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_function_name_str(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_script_id_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_script_id(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_script_resource_name_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_script_resource_name(i0 as *const CpuProfileNode);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_script_resource_name_str_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_script_resource_name_str(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_is_script_shared_cross_origin_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::is_script_shared_cross_origin(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_line_number_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_line_number(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_column_number_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_column_number(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_hit_line_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_hit_line_count(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_line_ticks_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = CpuProfileNode::get_line_ticks(i0 as *const CpuProfileNode, i1 as *mut LineTick, i2 as u32);
    r as usize
}

pub unsafe fn cpu_profile_node_get_bailout_reason_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_bailout_reason(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_hit_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_hit_count(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_node_id_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_node_id(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_source_type_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_source_type(i0 as *const CpuProfileNode);
    let w_r = rt::c_words::<CpuProfileNodeSourceType, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_node_get_children_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_children_count(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_child_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfileNode::get_child(i0 as *const CpuProfileNode, i1 as i32);
    r as usize
}

pub unsafe fn cpu_profile_node_get_parent_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_parent(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_node_get_deopt_infos_for_cxx(i0: usize) -> usize {
    let r = CpuProfileNode::get_deopt_infos(i0 as *const CpuProfileNode);
    r as usize
}

pub unsafe fn cpu_profile_delete_for_cxx(i0: usize) -> usize {
    CpuProfile::delete(i0 as *mut CpuProfile);
    0
}

pub unsafe fn cpu_profile_get_title_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_title(i0 as *const CpuProfile);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_get_top_down_root_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_top_down_root(i0 as *const CpuProfile);
    r as usize
}

pub unsafe fn cpu_profile_get_sample_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample(i0 as *const CpuProfile, i1 as i32);
    r as usize
}

pub unsafe fn cpu_profile_get_sample_timestamp_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_timestamp(i0 as *const CpuProfile, i1 as i32);
    r as usize
}

pub unsafe fn cpu_profile_get_sample_state_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_state(i0 as *const CpuProfile, i1 as i32);
    let w_r = rt::c_words::<StateTag, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_get_sample_embedder_state_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_embedder_state(i0 as *const CpuProfile, i1 as i32);
    let w_r = rt::c_words::<EmbedderStateTag, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profile_get_sample_context_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CpuProfile::get_sample_context(i0 as *const CpuProfile, i1 as i32);
    r as usize
}

pub unsafe fn cpu_profile_get_start_time_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_start_time(i0 as *const CpuProfile);
    r as usize
}

pub unsafe fn cpu_profile_get_end_time_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_end_time(i0 as *const CpuProfile);
    r as usize
}

pub unsafe fn cpu_profile_serialize_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    CpuProfile::serialize(
        i0 as *const CpuProfile,
        i1 as *mut OutputStream,
        CpuProfileSerializationFormat::from_raw(i2 as u32),
    );
    0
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
    pub unsafe fn serialize(this: *const Self, stream: *mut OutputStream, format: CpuProfileSerializationFormat) {
        Utils::api_check(
            matches!(format, CpuProfileSerializationFormat::JSON),
            c"v8::CpuProfile::Serialize".as_ptr(),
            c"Unknown serialization format".as_ptr(),
        );
        Utils::api_check(
            ((**(stream as *const *const OutputStreamVtable)).get_chunk_size)(stream) > 0,
            c"v8::CpuProfile::Serialize".as_ptr(),
            c"Invalid stream chunk size".as_ptr(),
        );
        let mut serializer = CpuProfileJSONSerializer::new(to_internal_cpu_profile(this));
        CpuProfileJSONSerializer::serialize(&raw mut serializer, stream);
    }
}

pub unsafe fn cpu_profile_get_samples_count_for_cxx(i0: usize) -> usize {
    let r = CpuProfile::get_samples_count(i0 as *const CpuProfile);
    r as usize
}

pub unsafe fn cpu_profiler_make_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::make(
        i0 as *mut v8_isolate::Isolate,
        CpuProfilingNamingMode::from_raw(i1 as u32),
        CpuProfilingLoggingMode::from_raw(i2 as u32),
    );
    r as usize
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
        i0 as *mut CpuProfilingOptions,
        CpuProfilingMode::from_raw(i1 as u32),
        i2 as u32,
        i3 as i32,
        rt::from_c_words::<MaybeLocal<Context>, 1>([i4]),
        CpuProfileSource::from_raw(i5 as u8),
    );
    0
}

pub unsafe fn cpu_profiling_options_raw_filter_context_for_cxx(i0: usize) -> usize {
    let r = CpuProfilingOptions::raw_filter_context(i0 as *const CpuProfilingOptions);
    r as usize
}

pub unsafe fn cpu_profiler_dispose_for_cxx(i0: usize) -> usize {
    v8_profiler::CpuProfiler::dispose(i0 as *mut v8_profiler::CpuProfiler);
    0
}

pub unsafe fn cpu_profiler_collect_sample_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_profiler::CpuProfiler::collect_sample(
        i0 as *mut v8_isolate::Isolate,
        rt::from_c_words::<optional<usize>, 2>([i1, i2]),
    );
    0
}

pub unsafe fn cpu_profiler_set_sampling_interval_for_cxx(i0: usize, i1: usize) -> usize {
    v8_profiler::CpuProfiler::set_sampling_interval(i0 as *mut v8_profiler::CpuProfiler, i1 as i32);
    0
}

pub unsafe fn cpu_profiler_set_use_precise_sampling_for_cxx(i0: usize, i1: usize) -> usize {
    v8_profiler::CpuProfiler::set_use_precise_sampling(i0 as *mut v8_profiler::CpuProfiler, i1 as u8 != 0);
    0
}

pub unsafe fn cpu_profiler_set_sample_context_extractor_for_cxx(i0: usize, i1: usize) -> usize {
    v8_profiler::CpuProfiler::set_sample_context_extractor(
        i0 as *mut v8_profiler::CpuProfiler,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>>(i1),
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
        this: *mut Self,
        extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        CpuProfiler::set_sample_context_extractor(this as *mut CpuProfiler, extractor);
    }
}

pub unsafe fn cpu_profiler_start_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::start(
        i0 as *mut v8_profiler::CpuProfiler,
        i1 as *mut CpuProfilingOptions,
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
        i0 as *mut v8_profiler::CpuProfiler,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as *mut CpuProfilingOptions,
        rt::from_c_words::<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>, 1>([i3]),
    );
    let w_r = rt::c_words::<CpuProfilingResult, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_for_cxx_string(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::start_string(
        i0 as *mut v8_profiler::CpuProfiler,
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
        i0 as *mut v8_profiler::CpuProfiler,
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
        i0 as *mut v8_profiler::CpuProfiler,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
        i2 as *mut CpuProfilingOptions,
        rt::from_c_words::<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>, 1>([i3]),
    );
    let w_r = rt::c_words::<CpuProfilingStatus, 1>(r);
    w_r[0]
}

pub unsafe fn cpu_profiler_start_profiling_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = v8_profiler::CpuProfiler::start_profiling(
        i0 as *mut v8_profiler::CpuProfiler,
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
        i0 as *mut v8_profiler::CpuProfiler,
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
        i0 as *mut v8_profiler::CpuProfiler,
        rt::from_c_words::<Local<v8_primitive::String>, 1>([i1]),
    );
    r as usize
}

pub unsafe fn cpu_profiler_stop_for_cxx(i0: usize, i1: usize) -> usize {
    let r = v8_profiler::CpuProfiler::stop(i0 as *mut v8_profiler::CpuProfiler, i1 as u32);
    r as usize
}

pub unsafe fn cpu_profiler_use_detailed_source_positions_for_profiling_for_cxx(i0: usize) -> usize {
    v8_profiler::CpuProfiler::use_detailed_source_positions_for_profiling(i0 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn code_event_get_code_start_address_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_start_address(i0 as *mut CodeEvent);
    r as usize
}

pub unsafe fn code_event_get_code_size_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_size(i0 as *mut CodeEvent);
    r as usize
}

pub unsafe fn code_event_get_function_name_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_function_name(i0 as *mut CodeEvent);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn code_event_get_script_name_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_script_name(i0 as *mut CodeEvent);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn code_event_get_script_line_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_script_line(i0 as *mut CodeEvent);
    r as usize
}

pub unsafe fn code_event_get_script_column_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_script_column(i0 as *mut CodeEvent);
    r as usize
}

pub unsafe fn code_event_get_code_type_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_type(i0 as *mut CodeEvent);
    let w_r = rt::c_words::<CodeEventType, 1>(r);
    w_r[0]
}

pub unsafe fn code_event_get_comment_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_comment(i0 as *mut CodeEvent);
    r as usize
}

pub unsafe fn code_event_get_previous_code_start_address_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_previous_code_start_address(i0 as *mut CodeEvent);
    r as usize
}

pub unsafe fn code_event_get_code_event_type_name_for_cxx(i0: usize) -> usize {
    let r = CodeEvent::get_code_event_type_name(CodeEventType::from_raw(i0 as u32));
    r as usize
}

pub unsafe fn code_event_handler_construct_for_cxx(i0: usize, i1: usize) -> usize {
    CodeEventHandler::construct(i0 as *mut CodeEventHandler, i1 as *mut v8_isolate::Isolate);
    0
}

pub unsafe fn code_event_handler_destroy_for_cxx(i0: usize) -> usize {
    CodeEventHandler::destroy(i0 as *mut CodeEventHandler);
    0
}

pub unsafe fn code_event_handler_destroy_delete_for_cxx(i0: usize) -> usize {
    CodeEventHandler::destroy(i0 as *mut CodeEventHandler);
    rt::operator_delete(i0 as *mut CodeEventHandler as *mut rt::c_void);
    0
}

pub unsafe fn code_event_handler_enable_for_cxx(i0: usize) -> usize {
    CodeEventHandler::enable(i0 as *mut CodeEventHandler);
    0
}

pub unsafe fn code_event_handler_disable_for_cxx(i0: usize) -> usize {
    CodeEventHandler::disable(i0 as *mut CodeEventHandler);
    0
}

pub unsafe fn heap_graph_edge_get_type_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_type(i0 as *const HeapGraphEdge);
    let w_r = rt::c_words::<HeapGraphEdgeType, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_edge_get_name_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_name(i0 as *const HeapGraphEdge);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_edge_get_from_node_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_from_node(i0 as *const HeapGraphEdge);
    r as usize
}

pub unsafe fn heap_graph_edge_get_to_node_for_cxx(i0: usize) -> usize {
    let r = HeapGraphEdge::get_to_node(i0 as *const HeapGraphEdge);
    r as usize
}

pub unsafe fn heap_graph_node_get_type_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_type(i0 as *const HeapGraphNode);
    let w_r = rt::c_words::<HeapGraphNodeType, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_node_get_name_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_name(i0 as *const HeapGraphNode);
    let w_r = rt::c_words::<Local<v8_primitive::String>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_graph_node_get_id_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_id(i0 as *const HeapGraphNode);
    r as usize
}

pub unsafe fn heap_graph_node_get_shallow_size_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_shallow_size(i0 as *const HeapGraphNode);
    r as usize
}

pub unsafe fn heap_graph_node_get_children_count_for_cxx(i0: usize) -> usize {
    let r = HeapGraphNode::get_children_count(i0 as *const HeapGraphNode);
    r as usize
}

pub unsafe fn heap_graph_node_get_child_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapGraphNode::get_child(i0 as *const HeapGraphNode, i1 as i32);
    r as usize
}

pub unsafe fn heap_snapshot_delete_for_cxx(i0: usize) -> usize {
    HeapSnapshot::delete(i0 as *mut HeapSnapshot);
    0
}

pub unsafe fn heap_snapshot_get_root_for_cxx(i0: usize) -> usize {
    let r = HeapSnapshot::get_root(i0 as *const HeapSnapshot);
    r as usize
}

pub unsafe fn heap_snapshot_get_node_by_id_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapSnapshot::get_node_by_id(i0 as *const HeapSnapshot, i1 as u32);
    r as usize
}

pub unsafe fn heap_snapshot_get_nodes_count_for_cxx(i0: usize) -> usize {
    let r = HeapSnapshot::get_nodes_count(i0 as *const HeapSnapshot);
    r as usize
}

pub unsafe fn heap_snapshot_get_node_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapSnapshot::get_node(i0 as *const HeapSnapshot, i1 as i32);
    r as usize
}

pub unsafe fn heap_snapshot_get_max_snapshot_js_object_id_for_cxx(i0: usize) -> usize {
    let r = HeapSnapshot::get_max_snapshot_js_object_id(i0 as *const HeapSnapshot);
    r as usize
}

pub unsafe fn heap_snapshot_serialize_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapSnapshot::serialize(
        i0 as *const HeapSnapshot,
        i1 as *mut OutputStream,
        HeapSnapshotSerializationFormat::from_raw(i2 as u32),
    );
    0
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
    pub unsafe fn serialize(this: *const Self, stream: *mut OutputStream, format: HeapSnapshotSerializationFormat) {
        Utils::api_check(
            matches!(format, HeapSnapshotSerializationFormat::JSON),
            c"v8::HeapSnapshot::Serialize".as_ptr(),
            c"Unknown serialization format".as_ptr(),
        );
        Utils::api_check(
            ((**(stream as *const *const OutputStreamVtable)).get_chunk_size)(stream) > 0,
            c"v8::HeapSnapshot::Serialize".as_ptr(),
            c"Invalid stream chunk size".as_ptr(),
        );
        rt::object!(serializer = HeapSnapshotJSONSerializer::construct(to_internal_heap_snapshot(this)));
        HeapSnapshotJSONSerializer::serialize(serializer, stream);
    }
}

pub unsafe fn heap_profiler_get_snapshot_count_for_cxx(i0: usize) -> usize {
    let r = HeapProfiler::get_snapshot_count(i0 as *mut HeapProfiler);
    r as usize
}

pub unsafe fn heap_profiler_query_objects_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    HeapProfiler::query_objects(
        i0 as *mut HeapProfiler,
        rt::from_c_words::<Local<Context>, 1>([i1]),
        i2 as *mut QueryObjectPredicate,
        i3 as *mut VectorObjectGlobal,
    );
    0
}

pub unsafe fn heap_profiler_get_heap_snapshot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::get_heap_snapshot(i0 as *mut HeapProfiler, i1 as i32);
    r as usize
}

pub unsafe fn heap_profiler_get_object_id_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::get_object_id(i0 as *mut HeapProfiler, rt::from_c_words::<Local<Value>, 1>([i1]));
    r as usize
}

pub unsafe fn heap_profiler_get_object_id_for_cxx_void(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::get_object_id_void(i0 as *mut HeapProfiler, i1 as *mut rt::c_void);
    r as usize
}

pub unsafe fn heap_profiler_find_object_by_id_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::find_object_by_id(i0 as *mut HeapProfiler, i1 as u32);
    let w_r = rt::c_words::<Local<Value>, 1>(r);
    w_r[0]
}

pub unsafe fn heap_profiler_clear_object_ids_for_cxx(i0: usize) -> usize {
    HeapProfiler::clear_object_ids(i0 as *mut HeapProfiler);
    0
}

pub unsafe fn heap_profiler_take_heap_snapshot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::take_heap_snapshot(i0 as *mut HeapProfiler, i1 as *const HeapSnapshotOptions);
    r as usize
}

pub unsafe fn heap_profiler_take_heap_snapshot_for_cxx_activity_control(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = HeapProfiler::take_heap_snapshot_activity_control(
        i0 as *mut HeapProfiler,
        i1 as *mut ActivityControl,
        i2 as *mut HeapProfilerContextNameResolver,
        i3 as u8 != 0,
        i4 as u8 != 0,
    );
    r as usize
}

pub unsafe fn heap_profiler_get_detached_js_wrapper_objects_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::get_detached_js_wrapper_objects(i0 as *mut VectorValueLocal, i1 as *mut HeapProfiler);
    i0
}

pub unsafe fn heap_profiler_start_tracking_heap_objects_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::start_tracking_heap_objects(i0 as *mut HeapProfiler, i1 as u8 != 0);
    0
}

pub unsafe fn heap_profiler_stop_tracking_heap_objects_for_cxx(i0: usize) -> usize {
    HeapProfiler::stop_tracking_heap_objects(i0 as *mut HeapProfiler);
    0
}

pub unsafe fn heap_profiler_get_heap_stats_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = HeapProfiler::get_heap_stats(i0 as *mut HeapProfiler, i1 as *mut OutputStream, i2 as *mut isize);
    r as usize
}

pub unsafe fn heap_profiler_start_sampling_heap_profiler_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = HeapProfiler::start_sampling_heap_profiler(
        i0 as *mut HeapProfiler,
        i1 as usize,
        i2 as i32,
        i3 as SamplingFlags,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>>(i4),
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
        this: *mut Self,
        sample_interval: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) -> bool {
        heap_profiler::HeapProfiler::start_sampling_heap_profiler(
            this as *mut heap_profiler::HeapProfiler,
            sample_interval,
            stack_depth,
            flags,
            sample_context_extractor,
        )
    }
}

pub unsafe fn heap_profiler_stop_sampling_heap_profiler_for_cxx(i0: usize) -> usize {
    HeapProfiler::stop_sampling_heap_profiler(i0 as *mut HeapProfiler);
    0
}

pub unsafe fn heap_profiler_set_sampling_heap_profiler_interval_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::set_sampling_heap_profiler_interval(i0 as *mut HeapProfiler, i1 as usize);
    0
}

pub unsafe fn heap_profiler_get_sampling_heap_profiler_samples_for_cxx(i0: usize, i1: usize) -> usize {
    HeapProfiler::get_sampling_heap_profiler_samples(
        i0 as *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
        i1 as *mut HeapProfiler,
    );
    i0
}

pub unsafe fn heap_profiler_get_allocation_profile_for_cxx(i0: usize) -> usize {
    let r = HeapProfiler::get_allocation_profile(i0 as *mut HeapProfiler);
    r as usize
}

pub unsafe fn heap_profiler_delete_all_heap_snapshots_for_cxx(i0: usize) -> usize {
    HeapProfiler::delete_all_heap_snapshots(i0 as *mut HeapProfiler);
    0
}

pub unsafe fn embedder_graph_v8_node_for_cxx(i0: usize, i1: usize) -> usize {
    let r = EmbedderGraph::v8_node(i0 as *mut EmbedderGraph, i1 as *const Local<Data>);
    r as usize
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
    pub unsafe fn v8_node(this: *mut Self, data: *const Local<Data>) -> *mut EmbedderGraphNode {
        check!(Data::is_value(Local::<Data>::arrow(data)), c"data->IsValue()");
        ((**(this as *const *const EmbedderGraphVtable)).v8_node)(this, &(*data).as_value())
    }
}

pub unsafe fn heap_profiler_add_build_embedder_graph_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapProfiler::add_build_embedder_graph_callback(
        i0 as *mut HeapProfiler,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>(
            i1,
        ),
        i2 as *mut rt::c_void,
    );
    0
}

impl HeapProfiler {
    pub unsafe fn add_build_embedder_graph_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        heap_profiler::HeapProfiler::add_build_embedder_graph_callback(
            this as *mut heap_profiler::HeapProfiler,
            callback,
            data,
        );
    }
}

pub unsafe fn heap_profiler_remove_build_embedder_graph_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapProfiler::remove_build_embedder_graph_callback(
        i0 as *mut HeapProfiler,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>(
            i1,
        ),
        i2 as *mut rt::c_void,
    );
    0
}

impl HeapProfiler {
    pub unsafe fn remove_build_embedder_graph_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        heap_profiler::HeapProfiler::remove_build_embedder_graph_callback(
            this as *mut heap_profiler::HeapProfiler,
            callback,
            data,
        );
    }
}

pub unsafe fn heap_profiler_set_get_detachedness_callback_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    HeapProfiler::set_get_detachedness_callback(
        i0 as *mut HeapProfiler,
        rt::fn_from_word::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>,
        >(i1),
        i2 as *mut rt::c_void,
    );
    0
}

impl HeapProfiler {
    pub unsafe fn set_get_detachedness_callback(
        this: *mut Self,
        callback: Option<
            unsafe extern "C" fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8,
        >,
        data: *mut rt::c_void,
    ) {
        heap_profiler::HeapProfiler::set_get_detachedness_callback(
            this as *mut heap_profiler::HeapProfiler,
            callback,
            data,
        );
    }
}

pub unsafe fn heap_profiler_is_taking_snapshot_for_cxx(i0: usize) -> usize {
    let r = HeapProfiler::is_taking_snapshot(i0 as *mut HeapProfiler);
    r as usize
}

pub unsafe fn heap_profiler_copy_name_for_heap_snapshot_for_cxx(i0: usize, i1: usize) -> usize {
    let r = HeapProfiler::copy_name_for_heap_snapshot(i0 as *mut HeapProfiler, i1 as *const i8);
    r as usize
}

pub unsafe fn embedder_state_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    EmbedderStateScope::construct(
        i0 as *mut EmbedderStateScope,
        i1 as *mut v8_isolate::Isolate,
        rt::from_c_words::<Local<Context>, 1>([i2]),
        EmbedderStateTag::from_raw(i3 as u8),
    );
    0
}

pub unsafe fn embedder_state_scope_destroy_for_cxx(i0: usize) -> usize {
    EmbedderStateScope::destroy(i0 as *mut EmbedderStateScope);
    0
}

pub unsafe fn traced_reference_base_check_value_for_cxx(i0: usize) -> usize {
    TracedReferenceBase::check_value(i0 as *const TracedReferenceBase);
    0
}

pub unsafe fn c_function_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    CFunction::construct(i0 as *mut CFunction, i1 as *const rt::c_void, i2 as *const CFunctionInfo);
    0
}

pub unsafe fn c_function_info_construct_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    CFunctionInfo::construct(
        i0 as *mut CFunctionInfo,
        i1 as *const CTypeInfo,
        i2 as u32,
        i3 as *const CTypeInfo,
        Int64Representation::from_raw(i4 as u8),
    );
    0
}

pub unsafe fn c_function_info_argument_info_for_cxx(i0: usize, i1: usize) -> usize {
    let r = CFunctionInfo::argument_info(i0 as *const CFunctionInfo, i1 as u32);
    r as usize
}

pub unsafe fn get_function_template_data_v2_for_cxx(i0: usize, i1: usize) -> usize {
    let r = get_function_template_data_v2(i0 as *mut v8_isolate::Isolate, rt::from_c_words::<Local<Data>, 1>([i1]));
    let w_r = rt::c_words::<Local<Data>, 1>(r);
    w_r[0]
}

pub unsafe fn register_state_construct_for_cxx(i0: usize) -> usize {
    RegisterState::construct(i0 as *mut RegisterState);
    0
}

pub unsafe fn register_state_destroy_for_cxx(i0: usize) -> usize {
    RegisterState::destroy(i0 as *mut RegisterState);
    0
}

pub unsafe fn register_state_construct_copy_for_cxx(i0: usize, i1: usize) -> usize {
    RegisterState::construct_copy(i0 as *mut RegisterState, i1 as *const RegisterState);
    0
}

pub unsafe fn register_state_assign_for_cxx(i0: usize, i1: usize) -> usize {
    let r = RegisterState::assign(i0 as *mut RegisterState, i1 as *const RegisterState);
    r as usize
}

/// This is a wrapper function called from CallApiGetter builtin when profiling
/// or side-effect checking is enabled. It's supposed to set up the runtime
/// call stats scope and check if the getter has side-effects in case debugger
/// enabled the side-effects checking mode.
pub unsafe fn invoke_accessor_getter_callback(
    property: Local<v8_primitive::Name>,
    info: *const PropertyCallbackInfo<Value>,
) {
    // Leaving JavaScript.
    let i_isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
    let accessor_info = PropertyCallbackArguments::get_accessor_info(info);
    let getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>>(
            AccessorInfo::getter(accessor_info.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)),
        );
    if Isolate::should_check_side_effects(i_isolate) {
        let receiver_check_unsupported = DirectHandle::<Object>::new();
        if !Debug::perform_side_effect_check_for_accessor(
            Isolate::debug(i_isolate),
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
            info as *const rt::c_void
        )
    );
    rt::known(getter)(rt::same_bytes(property), info);
}

/// This is a wrapper function called from CallNamedInterceptorGetter builtin
/// when profiling or side-effect checking is enabled. It's supposed to set up
/// the runtime call stats scope and check if the getter has side-effects
/// in case debugger enabled the side-effects checking mode.
pub unsafe fn invoke_named_interceptor_getter_callback(
    property: Local<v8_primitive::Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // Leaving JavaScript.
    let i_isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
    let interceptor_info = PropertyCallbackArguments::get_interceptor_info::<Value>(info);
    let getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>>(
            InterceptorInfo::named_getter(
                interceptor_info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(i_isolate),
            ),
        );
    if Isolate::should_check_side_effects(i_isolate)
        && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(i_isolate), interceptor_info)
    {
        return Intercepted::Yes;
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(getter),
            ExceptionContext::NamedGetter,
            info as *const rt::c_void
        )
    );
    let intercepted = Intercepted::from_raw(rt::known(getter)(rt::same_bytes(property), info));
    intercepted
}

/// This is a wrapper function called from CallNamedInterceptorSetter builtin
/// when profiling or side-effect checking is enabled. It's supposed to set up
/// the runtime call stats scope and check if the setter has side-effects
/// in case debugger enabled the side-effects checking mode.
pub unsafe fn invoke_named_interceptor_setter_callback(
    property: Local<v8_primitive::Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    // Leaving JavaScript.
    let i_isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info) as *mut Isolate;
    let interceptor_info = PropertyCallbackArguments::get_interceptor_info::<Boolean>(info);
    let setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>>(
            InterceptorInfo::named_setter(
                interceptor_info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(i_isolate),
            ),
        );
    if Isolate::should_check_side_effects(i_isolate)
        && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(i_isolate), interceptor_info)
    {
        return Intercepted::Yes;
    }
    rt::object!(
        call_scope = ExternalCallbackScope::construct(
            i_isolate,
            rt::fn_address(setter),
            ExceptionContext::NamedSetter,
            info as *const rt::c_void
        )
    );
    let intercepted = Intercepted::from_raw(rt::known(setter)(rt::same_bytes(property), rt::same_bytes(value), info));
    intercepted
}

#[inline]
pub unsafe fn invoke_function_callback(info: *const FunctionCallbackInfo<Value>, mode: CallApiCallbackMode) {
    let i_isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
    let fti = get_target_function_template_info(info);
    let callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> =
        rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(
            FunctionTemplateInfo::callback(fti.arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)),
        );
    match mode {
        CallApiCallbackMode::Generic => {
            if Isolate::should_check_side_effects(i_isolate) {
                if !Debug::perform_side_effect_check_for_callback(
                    Isolate::debug(i_isolate),
                    handle::<Tagged<FunctionTemplateInfo>, FunctionTemplateInfo>(fti, i_isolate),
                ) {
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
            if FunctionCallbackInfo::<Value>::is_construct_call(info) {
                ExceptionContext::Constructor
            } else {
                ExceptionContext::Operation
            },
            info as *const rt::c_void
        )
    );
    rt::known(callback)(info);
}

pub unsafe fn external_memory_accounter_destroy_for_cxx(i0: usize) -> usize {
    ExternalMemoryAccounter::destroy(i0 as *mut ExternalMemoryAccounter);
    0
}

pub unsafe fn external_memory_accounter_construct_move_for_cxx(i0: usize, i1: usize) -> usize {
    ExternalMemoryAccounter::construct_move(i0 as *mut ExternalMemoryAccounter, i1 as *mut ExternalMemoryAccounter);
    0
}

pub unsafe fn external_memory_accounter_assign_move_for_cxx(i0: usize, i1: usize) -> usize {
    let r =
        ExternalMemoryAccounter::assign_move(i0 as *mut ExternalMemoryAccounter, i1 as *mut ExternalMemoryAccounter);
    r as usize
}

pub unsafe fn external_memory_accounter_increase_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ExternalMemoryAccounter::increase(i0 as *mut ExternalMemoryAccounter, i1 as *mut v8_isolate::Isolate, i2 as usize);
    0
}

pub unsafe fn external_memory_accounter_update_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ExternalMemoryAccounter::update(i0 as *mut ExternalMemoryAccounter, i1 as *mut v8_isolate::Isolate, i2 as isize);
    0
}

pub unsafe fn external_memory_accounter_decrease_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    ExternalMemoryAccounter::decrease(i0 as *mut ExternalMemoryAccounter, i1 as *mut v8_isolate::Isolate, i2 as usize);
    0
}

pub unsafe fn external_memory_accounter_get_total_amount_of_external_allocated_memory_for_testing_for_cxx(
    i0: usize,
) -> usize {
    let r = ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(
        i0 as *const v8_isolate::Isolate,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        i1 as *mut i32,
        i2 as u32,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx_u32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer_u32(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        i1 as *mut u32,
        i2 as u32,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx_f32(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer_f32(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        i1 as *mut f32,
        i2 as u32,
    );
    r as usize
}

pub unsafe fn try_to_copy_and_convert_array_to_cpp_buffer_for_cxx_f64(i0: usize, i1: usize, i2: usize) -> usize {
    let r = try_to_copy_and_convert_array_to_cpp_buffer_f64(
        rt::from_c_words::<Local<Array>, 1>([i0]),
        i1 as *mut f64,
        i2 as u32,
    );
    r as usize
}

pub unsafe fn source_location_to_string_for_cxx(i0: usize, i1: usize) -> usize {
    SourceLocation::to_string(i0 as *mut string, i1 as *const SourceLocation);
    i0
}
