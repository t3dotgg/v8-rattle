// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/heap-snapshot-generator.cc, src/profiler/heap-snapshot-generator.h
// What libv8.so has in another form than src/profiler/heap_snapshot_generator.rs, or alone.

use super::*;
use crate::include::v8_primitive::ExternalStringResourceBaseVtable;
use crate::include::v8_profiler::{
    ActivityControlVtable, EmbedderGraphNodeVtable, HeapProfilerContextNameResolverVtable, OutputStreamVtable,
};
use crate::lib::functional::__policy_func;

pub unsafe fn external_string_size_for_snapshot(object: Tagged<ExternalString>) -> i32 {
    let resource = get_external_string_resource(object);
    let external_string_size: usize = if !resource.is_null() {
        ((**(resource as *const *const ExternalStringResourceBaseVtable)).estimate_memory_usage)(resource)
    } else {
        0
    };
    if external_string_size == ExternalStringResourceBase::DEFAULT_MEMORY_ESTIMATE {
        return ExternalString::external_payload_size(object.arrow());
    }
    saturated_cast::<
        _,
        _,
        { SATURATE_FAST_OP_IS_SUPPORTED_2 },
        SaturateFastOp<i32, usize>,
        DstRangeRelationToSrcRangeImplSigned<i32, usize>,
    >(external_string_size)
}

impl HeapObjectsMap {
    pub unsafe fn push_heap_objects_stats(this: *mut Self, stream: *mut OutputStream, timestamp_us: *mut isize) -> u32 {
        Self::update_heap_objects_map(this);
        vector::emplace_back_with_arg(&raw mut (*this).time_intervals, (*this).next_id);
        let prefered_chunk_size: i32 = ((**(stream as *const *const OutputStreamVtable)).get_chunk_size)(stream);
        rt::scoped!(vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>, stats_buffer = vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::new());
        let mut entry_info = vector::front_mut(&raw mut (*this).entries);
        let end_entry_info = vector::back_mut(&raw mut (*this).entries).add(1);
        let mut time_interval_index: usize = 0;
        while time_interval_index < vector::size(&raw const (*this).time_intervals) {
            let time_interval = vector::index_mut(&raw mut (*this).time_intervals, time_interval_index);
            let time_interval_id = (*time_interval).id;
            let mut entries_size: u32 = 0;
            let start_entry_info = entry_info;
            while entry_info < end_entry_info && (*entry_info).id < time_interval_id {
                entries_size = entries_size.wrapping_add((*entry_info).size);
                entry_info = entry_info.add(1);
            }
            let entries_count = rt::ptr_diff(entry_info, start_entry_info) as u32;
            if (*time_interval).count != entries_count || (*time_interval).size != entries_size {
                let a = time_interval_index as u32;
                (*time_interval).count = entries_count;
                let p = &raw mut (*time_interval).count;
                (*time_interval).size = entries_size;
                let p_2 = &raw mut (*time_interval).size;
                vector::emplace_back_with_3_args(&raw mut stats_buffer, a, *p, *p_2);
                if vector::size(&raw const stats_buffer) as i32 >= prefered_chunk_size {
                    let result = WriteResult::from_raw(((**(stream as *const *const OutputStreamVtable))
                        .write_heap_stats_chunk)(
                        stream,
                        vector::front_mut(&raw mut stats_buffer),
                        vector::size(&raw const stats_buffer) as i32,
                    ));
                    if matches!(result, WriteResult::Abort) {
                        return Self::last_assigned_id(this);
                    }
                    vector::clear(&raw mut stats_buffer);
                }
            }
            time_interval_index += 1;
        }
        if !vector::empty(&raw const stats_buffer) {
            let result = WriteResult::from_raw(((**(stream as *const *const OutputStreamVtable))
                .write_heap_stats_chunk)(
                stream,
                vector::front_mut(&raw mut stats_buffer),
                vector::size(&raw const stats_buffer) as i32,
            ));
            if matches!(result, WriteResult::Abort) {
                return Self::last_assigned_id(this);
            }
        }
        ((**(stream as *const *const OutputStreamVtable)).end_of_stream)(stream);
        if !timestamp_us.is_null() {
            *timestamp_us = TimeDelta::in_microseconds(
                &(*vector::back_mut(&raw mut (*this).time_intervals))
                    .timestamp
                    .base
                    .sub((*vector::front_mut(&raw mut (*this).time_intervals)).timestamp),
            );
        }
        Self::last_assigned_id(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringRecorderVtable {
    pub record_shared_memory_usage: unsafe extern "C" fn(*mut ExternalStringRecorder, *const rt::c_void, usize),
}

unsafe extern "C" fn external_string_recorder_vtable_record_shared_memory_usage(
    p0: *mut ExternalStringRecorder,
    p1: *const rt::c_void,
    p2: usize,
) {
    ExternalStringRecorder::record_shared_memory_usage(p0, p1, p2)
}

pub static EXTERNAL_STRING_RECORDER_VTABLE: rt::Const<(rt::VTable<ExternalStringRecorderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExternalStringRecorderVtable {
            record_shared_memory_usage: external_string_recorder_vtable_record_shared_memory_usage,
        },
    },));

impl V8HeapExplorer {
    pub unsafe fn extract_string_references(this: *mut Self, entry: *mut HeapEntry, string: Tagged<String>) {
        Self::add_int_edge(
            this,
            entry,
            HeapGraphEdgeType::Internal,
            c"length".as_ptr(),
            String::length(string.arrow()) as i32,
        );
        if StringsStorage::needs_truncation((*this).names, String::length(string.arrow()))
            && !Self::is_script_source(this, string)
        {
            Self::add_bool_edge(this, entry, HeapGraphEdgeType::Internal, c"truncated".as_ptr(), true);
            Self::add_int_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"hash".as_ptr(),
                Name::ensure_hash(string.arrow() as *mut Name) as i32,
            );
        }
        if !String::is_one_byte_representation(string.arrow()) {
            Self::add_bool_edge(this, entry, HeapGraphEdgeType::Internal, c"two_byte_representation".as_ptr(), true);
        }
        if is_cons_string(string.base) {
            let cs = cast::<ConsString, String, _, Tagged<ConsString>>(string);
            Self::set_internal_reference(
                this,
                entry,
                c"first".as_ptr(),
                TaggedObject::from_tagged_impl(ConsString::first(cs.arrow()).base.base),
                offset_of!(ConsString, first) as i32,
            );
            Self::set_internal_reference(
                this,
                entry,
                c"second".as_ptr(),
                TaggedObject::from_tagged_impl(ConsString::second(cs.arrow()).base.base),
                offset_of!(ConsString, second) as i32,
            );
        } else if is_sliced_string_heap_object(string.base) {
            let ss = cast::<SlicedString, String, _, Tagged<SlicedString>>(string);
            Self::set_internal_reference(
                this,
                entry,
                c"parent".as_ptr(),
                TaggedObject::from_tagged_impl(SlicedString::parent(ss.arrow()).base.base),
                offset_of!(SlicedString, parent) as i32,
            );
            Self::add_int_edge(
                this,
                entry,
                HeapGraphEdgeType::Internal,
                c"offset".as_ptr(),
                SlicedString::offset(ss.arrow()),
            );
        } else if is_thin_string_heap_object(string.base) {
            let ts = cast::<ThinString, String, _, Tagged<ThinString>>(string);
            Self::set_internal_reference(
                this,
                entry,
                c"actual".as_ptr(),
                TaggedObject::from_tagged_impl(ThinString::actual(ts.arrow()).base.base),
                offset_of!(ThinString, actual) as i32,
            );
        } else if is_external_string_heap_object(string.base) {
            let es = cast::<ExternalString, String, _, Tagged<ExternalString>>(string);
            RawHashSetJSObject::insert(
                HeapSnapshotGenerator::get_cpp_heap_wrappers((*this).generator) as *mut RawHashSetJSObject,
                &raw const es,
            );
            let resource = get_external_string_resource(es);
            if !resource.is_null() {
                let mut recorder = ExternalStringRecorder::new(entry, this, (*this).generator, (*this).names);
                ((**(resource as *const *const ExternalStringResourceBaseVtable)).estimate_shared_memory_usage)(
                    resource,
                    &raw mut recorder as *mut SharedMemoryUsageRecorder,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextEnumerator {
    pub base: RootVisitor,
    pub isolate: *mut Isolate,
    pub handler: function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>>,
}

impl NativeContextEnumerator {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        handler: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>>,
    ) -> Self {
        let mut this = Self { base: RootVisitor::new(), isolate, handler: function::new_copy(handler) };
        this.base.vptr = rt::table!(NATIVE_CONTEXT_ENUMERATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers_impl_full_object_slot(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            'next: {
                let o = p.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
                if !heap_object::is_native_context(o) {
                    break 'next;
                }
                function::call_3(
                    &raw const (*this).handler,
                    handle::<NativeContext, Tagged<NativeContext>>(
                        cast::<NativeContext, Object, _, Tagged<NativeContext>>(o),
                        (*this).isolate,
                    ),
                );
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p as *mut SlotBase<FullObjectSlot, usize, 8>);
        }
    }

    #[inline]
    pub unsafe fn visit_root_pointers_impl_off_heap_object_slot(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let mut p = start;
        while p.base.base.lt(end.base.base) {
            'next: {
                let o = p.base.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
                if !heap_object::is_native_context(o) {
                    break 'next;
                }
                function::call_3(
                    &raw const (*this).handler,
                    handle::<NativeContext, Tagged<NativeContext>>(
                        cast::<NativeContext, Object, _, Tagged<NativeContext>>(o),
                        (*this).isolate,
                    ),
                );
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut p as *mut SlotBase<OffHeapObjectSlot, u32, 4>);
        }
    }
}

impl V8HeapExplorer {
    /// Modifies heap. Must not be run during heap traversal. Collects a temporary
    /// list of NativeContext objects and their tags. The list may be invalidated
    /// after running GC.
    pub unsafe fn collect_temporary_native_context_tags(ret: *mut VectorContextPair, this: *mut Self) {
        if (*this).native_context_name_resolver.is_null() {
            *ret = VectorContextPair::new();
            return;
        }
        let isolate = Heap::isolate((*this).heap);
        *ret = VectorContextPair::new();
        let _native_context_tags = rt::guard(ret);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            NativeContextEnumerator,
            enumerator = {
                rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>>);
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>>::construct(
                    t.p(),
                    CollectTemporaryNativeContextTagsClosure { this_: this, isolate, native_context_tags: ret },
                );
                NativeContextEnumerator::new(isolate, t.live())
            }
        );
        GlobalHandles::iterate_all_roots(Isolate::global_handles(isolate), &raw mut enumerator as *mut RootVisitor);
        TracedHandles::iterate(Isolate::traced_handles(isolate), &raw mut enumerator as *mut RootVisitor);
        core::mem::forget(_native_context_tags);
    }
}

impl CollectTemporaryNativeContextTagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: DirectHandle<NativeContext>) {
        let context = Utils::to_local_native_context(native_context);
        let mut tag: *const i8 =
            ((**((*(*this).this_).native_context_name_resolver
                as *const *const HeapProfilerContextNameResolverVtable))
                .get_name)((*(*this).this_).native_context_name_resolver, rt::same_bytes(context));
        VectorContextPair::emplace_back_context(
            (*this).native_context_tags,
            &mut rt::scoped(Global::with_isolate((*this).isolate as *mut v8_isolate::Isolate, context)).0,
            &raw mut tag,
        );
        PersistentBase::set_weak(
            &raw mut (*VectorContextPair::back_mut((*this).native_context_tags)).first
                as *mut PersistentBase<v8_context::Context>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8NodeImplVtable {
    pub destroy: unsafe extern "C" fn(*mut V8NodeImpl),
    pub delete: unsafe extern "C" fn(*mut V8NodeImpl),
    pub name: unsafe extern "C" fn(*mut V8NodeImpl) -> *const i8,
    pub size_in_bytes: unsafe extern "C" fn(*mut V8NodeImpl) -> usize,
    pub wrapper_node: unsafe extern "C" fn(*mut V8NodeImpl) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe extern "C" fn(*mut V8NodeImpl) -> bool,
    pub is_embedder_node: unsafe extern "C" fn(*mut V8NodeImpl) -> bool,
    pub name_prefix: unsafe extern "C" fn(*mut V8NodeImpl) -> *const i8,
    pub get_native_object: unsafe extern "C" fn(*mut V8NodeImpl) -> *mut rt::c_void,
    pub get_detachedness: unsafe extern "C" fn(*mut V8NodeImpl) -> u8,
    pub get_address: unsafe extern "C" fn(*mut V8NodeImpl) -> *const rt::c_void,
}

unsafe extern "C" fn v8_node_impl_vtable_destroy(p0: *mut V8NodeImpl) { V8NodeImpl::destroy(p0) }

unsafe extern "C" fn v8_node_impl_vtable_delete(p0: *mut V8NodeImpl) {
    V8NodeImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_node_impl_vtable_name(p0: *mut V8NodeImpl) -> *const i8 { V8NodeImpl::name(p0) }

unsafe extern "C" fn v8_node_impl_vtable_size_in_bytes(p0: *mut V8NodeImpl) -> usize { V8NodeImpl::size_in_bytes(p0) }

unsafe extern "C" fn v8_node_impl_vtable_wrapper_node(p0: *mut V8NodeImpl) -> *mut EmbedderGraphNode {
    EmbedderGraphNode::wrapper_node(p0 as *mut EmbedderGraphNode)
}

unsafe extern "C" fn v8_node_impl_vtable_is_root_node(p0: *mut V8NodeImpl) -> bool {
    EmbedderGraphNode::is_root_node(p0 as *mut EmbedderGraphNode)
}

unsafe extern "C" fn v8_node_impl_vtable_is_embedder_node(p0: *mut V8NodeImpl) -> bool {
    V8NodeImpl::is_embedder_node(p0)
}

unsafe extern "C" fn v8_node_impl_vtable_name_prefix(p0: *mut V8NodeImpl) -> *const i8 {
    EmbedderGraphNode::name_prefix(p0 as *mut EmbedderGraphNode)
}

unsafe extern "C" fn v8_node_impl_vtable_get_native_object(p0: *mut V8NodeImpl) -> *mut rt::c_void {
    EmbedderGraphNode::get_native_object(p0 as *mut EmbedderGraphNode)
}

unsafe extern "C" fn v8_node_impl_vtable_get_detachedness(p0: *mut V8NodeImpl) -> u8 {
    EmbedderGraphNode::get_detachedness(p0 as *mut EmbedderGraphNode) as u8
}

unsafe extern "C" fn v8_node_impl_vtable_get_address(p0: *mut V8NodeImpl) -> *const rt::c_void {
    EmbedderGraphNode::get_address(p0 as *mut EmbedderGraphNode)
}

pub static V8_NODE_IMPL_VTABLE: rt::Const<(rt::VTable<V8NodeImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: V8NodeImplVtable {
        destroy: v8_node_impl_vtable_destroy,
        delete: v8_node_impl_vtable_delete,
        name: v8_node_impl_vtable_name,
        size_in_bytes: v8_node_impl_vtable_size_in_bytes,
        wrapper_node: v8_node_impl_vtable_wrapper_node,
        is_root_node: v8_node_impl_vtable_is_root_node,
        is_embedder_node: v8_node_impl_vtable_is_embedder_node,
        name_prefix: v8_node_impl_vtable_name_prefix,
        get_native_object: v8_node_impl_vtable_get_native_object,
        get_detachedness: v8_node_impl_vtable_get_detachedness,
        get_address: v8_node_impl_vtable_get_address,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphImplVtable {
    pub v8_node: unsafe extern "C" fn(*mut EmbedderGraphImpl, *const Local<Value>) -> *mut EmbedderGraphNode,
    pub v8_node_2: unsafe extern "C" fn(*mut EmbedderGraphImpl, *const Local<Data>) -> *mut EmbedderGraphNode,
    pub add_node: unsafe extern "C" fn(*mut EmbedderGraphImpl, usize) -> *mut EmbedderGraphNode,
    pub add_edge:
        unsafe extern "C" fn(*mut EmbedderGraphImpl, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_weak_edge:
        unsafe extern "C" fn(*mut EmbedderGraphImpl, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_native_size: unsafe extern "C" fn(*mut EmbedderGraphImpl, usize),
    pub destroy: unsafe extern "C" fn(*mut EmbedderGraphImpl),
    pub delete: unsafe extern "C" fn(*mut EmbedderGraphImpl),
}

unsafe extern "C" fn embedder_graph_impl_vtable_v8_node(
    p0: *mut EmbedderGraphImpl,
    p1: *const Local<Value>,
) -> *mut EmbedderGraphNode {
    EmbedderGraphImpl::v8_node(p0, p1)
}

unsafe extern "C" fn embedder_graph_impl_vtable_v8_node_2(
    p0: *mut EmbedderGraphImpl,
    p1: *const Local<Data>,
) -> *mut EmbedderGraphNode {
    EmbedderGraphImpl::v8_node_data(p0, p1)
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_node(
    p0: *mut EmbedderGraphImpl,
    p1: usize,
) -> *mut EmbedderGraphNode {
    EmbedderGraphImpl::add_node(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_edge(
    p0: *mut EmbedderGraphImpl,
    p1: *mut EmbedderGraphNode,
    p2: *mut EmbedderGraphNode,
    p3: *const i8,
) {
    EmbedderGraphImpl::add_edge(p0, p1, p2, p3)
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_weak_edge(
    p0: *mut EmbedderGraphImpl,
    p1: *mut EmbedderGraphNode,
    p2: *mut EmbedderGraphNode,
    p3: *const i8,
) {
    EmbedderGraphImpl::add_weak_edge(p0, p1, p2, p3)
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_native_size(p0: *mut EmbedderGraphImpl, p1: usize) {
    EmbedderGraphImpl::add_native_size(p0, p1)
}

unsafe extern "C" fn embedder_graph_impl_vtable_destroy(p0: *mut EmbedderGraphImpl) { EmbedderGraphImpl::destroy(p0) }

unsafe extern "C" fn embedder_graph_impl_vtable_delete(p0: *mut EmbedderGraphImpl) {
    EmbedderGraphImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static EMBEDDER_GRAPH_IMPL_VTABLE: rt::Const<(rt::VTable<EmbedderGraphImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderGraphImplVtable {
            v8_node: embedder_graph_impl_vtable_v8_node,
            v8_node_2: embedder_graph_impl_vtable_v8_node_2,
            add_node: embedder_graph_impl_vtable_add_node,
            add_edge: embedder_graph_impl_vtable_add_edge,
            add_weak_edge: embedder_graph_impl_vtable_add_weak_edge,
            add_native_size: embedder_graph_impl_vtable_add_native_size,
            destroy: embedder_graph_impl_vtable_destroy,
            delete: embedder_graph_impl_vtable_delete,
        },
    },));

pub unsafe fn embedder_graph_node_name(names: *mut StringsStorage, node: *mut EmbedderGraphNode) -> *const i8 {
    let prefix: *const i8 = ((**(node as *const *const EmbedderGraphNodeVtable)).name_prefix)(node);
    if !prefix.is_null() {
        StringsStorage::get_formatted(
            names,
            c"%s %s".as_ptr(),
            rt::va!(prefix, ((**(node as *const *const EmbedderGraphNodeVtable)).name)(node)),
        )
    } else {
        StringsStorage::get_copy(names, ((**(node as *const *const EmbedderGraphNodeVtable)).name)(node))
    }
}

pub unsafe fn embedder_graph_node_type(node: *mut EmbedderGraphNode) -> HeapEntryType {
    if ((**(node as *const *const EmbedderGraphNodeVtable)).is_root_node)(node) {
        HeapEntryType::Synthetic
    } else {
        HeapEntryType::Native
    }
}

impl EmbedderGraphEntriesAllocator {
    pub unsafe fn allocate_entry(this: *mut Self, ptr: *mut rt::c_void) -> *mut HeapEntry {
        let node = ptr as *mut EmbedderGraphNode;
        let size: usize = ((**(node as *const *const EmbedderGraphNodeVtable)).size_in_bytes)(node);
        let mut lookup_address = ((**(node as *const *const EmbedderGraphNodeVtable)).get_native_object)(node) as usize;
        let mut accessed = MarkEntryAccessed::Yes;
        let mut is_native_object = IsNativeObject::No;
        if lookup_address == 0 {
            // If there is not a native object associated with this embedder object,
            // then request the address of the embedder object.
            lookup_address = ((**(node as *const *const EmbedderGraphNodeVtable)).get_address)(node) as usize;
            is_native_object = IsNativeObject::Yes;
        }
        if lookup_address == 0 {
            // If the Node implementation did not provide either a native address or an
            // embedder address, then use the address of the Node itself for the lookup.
            // In this case, we'll set the "accessed" flag on the newly created
            // HeapEntry to false, to indicate that this entry should not persist for
            // future snapshots.
            lookup_address = node as usize;
            accessed = MarkEntryAccessed::No;
        }
        let id =
            HeapObjectsMap::find_or_add_entry((*this).heap_object_map, lookup_address, 0, accessed, is_native_object);
        let mut name = embedder_graph_node_name((*this).names, node);
        if strcmp(name, c"Window".as_ptr()) == 0 {
            // The name "Window" is confusing in the heap snapshot, as many JS objects
            // also have this name. To clearly mark the oilpan object, we append "
            // (cppgc)" to the name.
            // Note that the string "Window" that arrives here originates from generated
            // bindings code, so even though it is not nice to change the name here,
            // changing the name somewhere else is more complex.
            name = c"Window (cppgc)".as_ptr();
        }
        let heap_entry = HeapSnapshot::add_entry(
            (*this).snapshot,
            embedder_graph_node_type(node),
            name,
            id,
            size as i32 as usize,
            0,
        );
        HeapEntry::set_detachedness(
            heap_entry,
            NodeDetachedness::from_raw(((**(node as *const *const EmbedderGraphNodeVtable)).get_detachedness)(node)),
        );
        heap_entry
    }
}

impl NativeObjectsExplorer {
    pub unsafe fn merge_node_into_entry(
        this: *mut Self,
        entry: *mut HeapEntry,
        original_node: *mut EmbedderGraphNode,
        wrapper_node: *mut EmbedderGraphNode,
    ) {
        // The wrapper node may be an embedder node (for testing purposes) or a V8
        // node (production code).
        if !((**(wrapper_node as *const *const EmbedderGraphNodeVtable)).is_embedder_node)(wrapper_node) {
            // For V8 nodes only we can add a lookup.
            let v8_node = wrapper_node as *mut V8NodeImpl;
            let object = V8NodeImpl::get_object(v8_node);
            if !((**(original_node as *const *const EmbedderGraphNodeVtable)).get_native_object)(original_node)
                .is_null()
            {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
                HeapObjectsMap::add_merged_native_entry(
                    (*this).heap_object_map,
                    ((**(original_node as *const *const EmbedderGraphNodeVtable)).get_native_object)(original_node),
                    heap_object.address(),
                );
            }
        }
        HeapEntry::set_detachedness(
            entry,
            NodeDetachedness::from_raw(
                ((**(original_node as *const *const EmbedderGraphNodeVtable)).get_detachedness)(original_node),
            ),
        );
        HeapEntry::set_name(
            entry,
            HeapSnapshotGenerator::merge_names(
                (*this).names,
                embedder_graph_node_name((*this).names, original_node),
                HeapEntry::name(entry),
            ),
        );
        HeapEntry::set_type(entry, embedder_graph_node_type(original_node));
        HeapEntry::add_self_size(
            entry,
            ((**(original_node as *const *const EmbedderGraphNodeVtable)).size_in_bytes)(original_node),
        );
    }

    /// Returns an entry for a given node, where node may be a V8 node or an
    /// embedder node. Returns the coresponding wrapper node if present.
    pub unsafe fn entry_for_embedder_graph_node(this: *mut Self, mut node: *mut EmbedderGraphNode) -> *mut HeapEntry {
        // Return the entry for the wrapper node if present.
        if !((**(node as *const *const EmbedderGraphNodeVtable)).wrapper_node)(node).is_null() {
            node = ((**(node as *const *const EmbedderGraphNodeVtable)).wrapper_node)(node);
        }
        // Node is EmbedderNode.
        if ((**(node as *const *const EmbedderGraphNodeVtable)).is_embedder_node)(node) {
            return HeapSnapshotGenerator::find_or_add_entry(
                (*this).generator,
                node as *mut rt::c_void,
                (*this).embedder_graph_entries_allocator.get(),
            );
        }
        // Node is V8NodeImpl.
        let object = V8NodeImpl::get_object(node as *mut V8NodeImpl);
        if is_smi_object(object) {
            return ptr::null_mut();
        }
        let entry = HeapSnapshotGenerator::find_entry(
            (*this).generator,
            cast::<Object, Object, _, TaggedObject>(object).base.ptr() as *mut rt::c_void,
        );
        entry
    }

    pub unsafe fn iterate_and_extract_references(this: *mut Self, generator: *mut HeapSnapshotGenerator) -> bool {
        (*this).generator = generator;
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Native objects can be replaced while their JS wrapper survives.
        // Rebuild these associations each snapshot instead of retaining
        // stale native addresses for live wrapper entries.
        HeapObjectsMap::clear_merged_native_entries((*this).heap_object_map);
        {
            rt::temp!(t, FlatHashSetJSObject);
            CppGraphBuilder::run(
                CppHeap::from(Heap::cpp_heap(Isolate::heap_mut((*this).isolate))),
                (*this).generator,
                {
                    HeapSnapshotGenerator::take_cpp_heap_wrappers(t.p(), (*this).generator);
                    t.live()
                },
            );
        }
        if V8_FLAGS.heap_profiler_use_embedder_graph.to_value()
            && HeapProfiler::has_build_embedder_graph_callback(HeapSnapshot::profiler((*this).snapshot))
        {
            rt::scoped!(EmbedderGraphImpl, graph = EmbedderGraphImpl::new());
            HeapProfiler::build_embedder_graph(
                HeapSnapshot::profiler((*this).snapshot),
                (*this).isolate,
                &raw mut graph as *mut EmbedderGraph,
            );
            let range = EmbedderGraphImpl::nodes(&raw mut graph);
            for node in rt::each(VectorEmbedderGraphNode::begin(range).__i, VectorEmbedderGraphNode::end(range).__i) {
                // Only add embedder nodes as V8 nodes have been added already by the
                // V8HeapExplorer.
                let object = (*node).arrow();
                if !((**(object as *const *const EmbedderGraphNodeVtable)).is_embedder_node)(object) {
                    continue;
                }
                let entry = Self::entry_for_embedder_graph_node(this, (*node).get());
                if !entry.is_null() {
                    let object_2 = (*node).arrow();
                    if ((**(object_2 as *const *const EmbedderGraphNodeVtable)).is_root_node)(object_2) {
                        HeapEntry::set_indexed_auto_index_reference(
                            HeapSnapshot::gc_roots((*this).snapshot),
                            HeapGraphEdgeType::Element,
                            entry,
                            (*this).generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                    let object_3 = (*node).arrow();
                    if !((**(object_3 as *const *const EmbedderGraphNodeVtable)).wrapper_node)(object_3).is_null() {
                        Self::merge_node_into_entry(this, entry, (*node).get(), {
                            let object_4 = (*node).arrow();
                            ((**(object_4 as *const *const EmbedderGraphNodeVtable)).wrapper_node)(object_4)
                        });
                    }
                }
            }
            // Fill edges of the graph.
            let range_2 = EmbedderGraphImpl::edges(&raw mut graph);
            for edge in rt::each(vector::begin(range_2).__i, vector::end(range_2).__i) {
                // |from| and |to| can be nullptr if the corresponding node is a V8 node
                // pointing to a Smi.
                let from = Self::entry_for_embedder_graph_node(this, (*edge).from);
                if from.is_null() {
                    continue;
                }
                let to = Self::entry_for_embedder_graph_node(this, (*edge).to);
                if to.is_null() {
                    continue;
                }
                if (*edge).is_weak {
                    if (*edge).name.is_null() {
                        // Unlike Element the edge type Weak requires a name, so we use
                        // set_named_auto_index_reference here to create a name for the index.
                        HeapEntry::set_named_auto_index_reference(
                            from,
                            HeapGraphEdgeType::Weak,
                            ptr::null(),
                            to,
                            (*this).names,
                            (*this).generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    } else {
                        HeapEntry::set_named_reference(
                            from,
                            HeapGraphEdgeType::Weak,
                            StringsStorage::get_copy((*this).names, (*edge).name),
                            to,
                            (*this).generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                } else if (*edge).name.is_null() {
                    HeapEntry::set_indexed_auto_index_reference(
                        from,
                        HeapGraphEdgeType::Element,
                        to,
                        (*this).generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                } else {
                    HeapEntry::set_named_reference(
                        from,
                        HeapGraphEdgeType::Internal,
                        StringsStorage::get_copy((*this).names, (*edge).name),
                        to,
                        (*this).generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                }
            }
            HeapSnapshot::set_extra_native_bytes((*this).snapshot, EmbedderGraphImpl::native_size(&raw const graph));
        }
        (*this).generator = ptr::null_mut();
        true
    }
}

impl HeapSnapshotGenerator {
    pub unsafe fn progress_report(this: *mut Self, force: bool) -> bool {
        let progress_report_granularity: i32 = 10000;
        if !(*this).control.is_null() && (force || (*this).progress_counter % progress_report_granularity as u32 == 0) {
            return matches!(
                ControlOption::from_raw(((**((*this).control as *const *const ActivityControlVtable))
                    .report_progress_value)(
                    (*this).control, (*this).progress_counter, (*this).progress_total
                )),
                ControlOption::Continue
            );
        }
        true
    }
}
