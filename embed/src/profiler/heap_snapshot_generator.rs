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

pub unsafe fn external_string_size_for_snapshot(object: Tagged<ExternalString>) -> i32 {
    let resource = get_external_string_resource(object);
    let external_string_size: usize = if !resource.is_null() {
        ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).estimate_memory_usage)(resource.raw())
    } else {
        0
    };
    if external_string_size == ExternalStringResourceBase::DEFAULT_MEMORY_ESTIMATE {
        return object.external_payload_size();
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
    pub unsafe fn push_heap_objects_stats(&self, stream: Ptr<OutputStream>, timestamp_us: Ptr<isize>) -> u32 {
        self.update_heap_objects_map();
        self.time_intervals.emplace_back_with_arg::<Ptr<u32>, _>(self.next_id);
        let prefered_chunk_size: i32 = ((*stream.cast::<Ptr<OutputStreamVtable>>()).get_chunk_size)(stream.raw());
        rt::scoped!(vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>, stats_buffer = vector::<HeapStatsUpdate, allocator<HeapStatsUpdate>>::new());
        let mut entry_info = self.entries.front_mut();
        let end_entry_info = self.entries.back_mut().add(1);
        let mut time_interval_index: usize = 0;
        while time_interval_index < self.time_intervals.size() {
            let time_interval = self.time_intervals.index_mut(time_interval_index);
            let time_interval_id = time_interval.id;
            let mut entries_size: u32 = 0;
            let start_entry_info = entry_info;
            while entry_info < end_entry_info && entry_info.id < time_interval_id {
                entries_size = entries_size.wrapping_add(entry_info.size);
                entry_info = entry_info.add(1);
            }
            let entries_count = rt::ptr_diff(entry_info, start_entry_info) as u32;
            if time_interval.count != entries_count || time_interval.size != entries_size {
                let time_interval_index_2 = time_interval_index as u32;
                time_interval.m().count = entries_count;
                let p = time_interval.count.p();
                time_interval.m().size = entries_size;
                let p_2 = time_interval.size.p();
                stats_buffer.emplace_back_with_3_args(time_interval_index_2, *p, *p_2);
                if stats_buffer.size() as i32 >= prefered_chunk_size {
                    let result = WriteResult::from_raw(((*stream.cast::<Ptr<OutputStreamVtable>>())
                        .write_heap_stats_chunk)(
                        stream.raw(),
                        stats_buffer.front_mut().raw(),
                        stats_buffer.size() as i32,
                    ));
                    if matches!(result, WriteResult::Abort) {
                        return self.last_assigned_id();
                    }
                    stats_buffer.clear();
                }
            }
            time_interval_index += 1;
        }
        if !stats_buffer.empty() {
            let result = WriteResult::from_raw(((*stream.cast::<Ptr<OutputStreamVtable>>()).write_heap_stats_chunk)(
                stream.raw(),
                stats_buffer.front_mut().raw(),
                stats_buffer.size() as i32,
            ));
            if matches!(result, WriteResult::Abort) {
                return self.last_assigned_id();
            }
        }
        ((*stream.cast::<Ptr<OutputStreamVtable>>()).end_of_stream)(stream.raw());
        if !timestamp_us.is_null() {
            *timestamp_us.m() = self
                .time_intervals
                .back_mut()
                .timestamp
                .sub(self.time_intervals.front_mut().timestamp)
                .in_microseconds();
        }
        self.last_assigned_id()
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
    (*p0).record_shared_memory_usage(Ptr::new(p1), p2)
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
    pub unsafe fn extract_string_references(&self, entry: Ptr<HeapEntry>, string: Tagged<String>) {
        self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"length".p(), string.length() as i32);
        if self.names.needs_truncation(string.length()) && !self.is_script_source(string) {
            self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"truncated".p(), true);
            self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"hash".p(), string.ensure_hash() as i32);
        }
        if !string.is_one_byte_representation() {
            self.add_bool_edge(entry, HeapGraphEdgeType::Internal, c"two_byte_representation".p(), true);
        }
        if is_cons_string(string.base) {
            let cs = cast::<ConsString, String, _, Tagged<ConsString>>(string);
            self.set_internal_reference(
                entry,
                c"first".p(),
                TaggedObject::from_tagged_impl(cs.first().base.base),
                offset_of!(ConsString, first) as i32,
            );
            self.set_internal_reference(
                entry,
                c"second".p(),
                TaggedObject::from_tagged_impl(cs.second().base.base),
                offset_of!(ConsString, second) as i32,
            );
        } else if is_sliced_string_heap_object(string.base) {
            let ss = cast::<SlicedString, String, _, Tagged<SlicedString>>(string);
            self.set_internal_reference(
                entry,
                c"parent".p(),
                TaggedObject::from_tagged_impl(ss.parent().base.base),
                offset_of!(SlicedString, parent) as i32,
            );
            self.add_int_edge(entry, HeapGraphEdgeType::Internal, c"offset".p(), (*ss.arrow()).offset());
        } else if is_thin_string_heap_object(string.base) {
            let ts = cast::<ThinString, String, _, Tagged<ThinString>>(string);
            self.set_internal_reference(
                entry,
                c"actual".p(),
                TaggedObject::from_tagged_impl(ts.actual().base.base),
                offset_of!(ThinString, actual) as i32,
            );
        } else if is_external_string_heap_object(string.base) {
            let es = cast::<ExternalString, String, _, Tagged<ExternalString>>(string);
            RawHashSetJSObject::insert::<ExternalString>(&*self.generator.get_cpp_heap_wrappers(), es.p());
            let resource = get_external_string_resource(es);
            if !resource.is_null() {
                let mut recorder = ExternalStringRecorder::new(entry, self.p(), self.generator, self.names);
                ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).estimate_shared_memory_usage)(
                    resource.raw(),
                    recorder.p().raw() as *mut SharedMemoryUsageRecorder,
                );
            }
        }
    }
}

impl CollectTemporaryNativeContextTagsClosure {
    #[inline]
    pub unsafe fn call(&self, native_context: DirectHandle<NativeContext>) {
        let context = Utils::to_local_native_context(native_context);
        let mut tag =
            Ptr::new(((*self.this_.native_context_name_resolver.cast::<Ptr<HeapProfilerContextNameResolverVtable>>())
                .get_name)(self.this_.native_context_name_resolver.raw(), rt::same_bytes(context)));
        self.native_context_tags.emplace_back_global::<Ptr<Ptr<i8>>>(
            Ptr::to(&mut rt::scoped(Global::with_isolate(self.isolate.cast(), context)).0),
            tag.p(),
        );
        self.native_context_tags.back_mut().first.set_weak();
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

unsafe extern "C" fn v8_node_impl_vtable_destroy(p0: *mut V8NodeImpl) { (*p0).destroy() }

unsafe extern "C" fn v8_node_impl_vtable_delete(p0: *mut V8NodeImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn v8_node_impl_vtable_name(p0: *mut V8NodeImpl) -> *const i8 { (*p0).name().raw() }

unsafe extern "C" fn v8_node_impl_vtable_size_in_bytes(p0: *mut V8NodeImpl) -> usize { (*p0).size_in_bytes() }

unsafe extern "C" fn v8_node_impl_vtable_wrapper_node(p0: *mut V8NodeImpl) -> *mut EmbedderGraphNode {
    let p_ = Ptr::new(p0 as *mut EmbedderGraphNode).wrapper_node();
    p_.raw()
}

unsafe extern "C" fn v8_node_impl_vtable_is_root_node(p0: *mut V8NodeImpl) -> bool {
    Ptr::new(p0 as *mut EmbedderGraphNode).is_root_node()
}

unsafe extern "C" fn v8_node_impl_vtable_is_embedder_node(p0: *mut V8NodeImpl) -> bool { (*p0).is_embedder_node() }

unsafe extern "C" fn v8_node_impl_vtable_name_prefix(p0: *mut V8NodeImpl) -> *const i8 {
    Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw()
}

unsafe extern "C" fn v8_node_impl_vtable_get_native_object(p0: *mut V8NodeImpl) -> *mut rt::c_void {
    Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw()
}

unsafe extern "C" fn v8_node_impl_vtable_get_detachedness(p0: *mut V8NodeImpl) -> u8 {
    Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8
}

unsafe extern "C" fn v8_node_impl_vtable_get_address(p0: *mut V8NodeImpl) -> *const rt::c_void {
    Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw()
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
    pub add_node: unsafe extern "C" fn(*mut EmbedderGraphImpl, u64) -> *mut EmbedderGraphNode,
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
    let p_ = (*p0).v8_node(Ptr::new(p1));
    p_.raw()
}

unsafe extern "C" fn embedder_graph_impl_vtable_v8_node_2(
    p0: *mut EmbedderGraphImpl,
    p1: *const Local<Data>,
) -> *mut EmbedderGraphNode {
    let p_ = (*p0).v8_node_data(Ptr::new(p1));
    p_.raw()
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_node(
    p0: *mut EmbedderGraphImpl,
    p1: u64,
) -> *mut EmbedderGraphNode {
    let p_ = (*p0).add_node(rt::same_bytes(p1));
    p_.raw()
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_edge(
    p0: *mut EmbedderGraphImpl,
    p1: *mut EmbedderGraphNode,
    p2: *mut EmbedderGraphNode,
    p3: *const i8,
) {
    (*p0).add_edge(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_weak_edge(
    p0: *mut EmbedderGraphImpl,
    p1: *mut EmbedderGraphNode,
    p2: *mut EmbedderGraphNode,
    p3: *const i8,
) {
    (*p0).add_weak_edge(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
}

unsafe extern "C" fn embedder_graph_impl_vtable_add_native_size(p0: *mut EmbedderGraphImpl, p1: usize) {
    (*p0).add_native_size(p1)
}

unsafe extern "C" fn embedder_graph_impl_vtable_destroy(p0: *mut EmbedderGraphImpl) { (*p0).destroy() }

unsafe extern "C" fn embedder_graph_impl_vtable_delete(p0: *mut EmbedderGraphImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

pub unsafe fn embedder_graph_node_name(names: Ptr<StringsStorage>, node: Ptr<EmbedderGraphNode>) -> Ptr<i8> {
    let prefix = Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).name_prefix)(node.raw()));
    if !prefix.is_null() {
        names.get_formatted(
            c"%s %s".p(),
            rt::va!(prefix, Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).name)(node.raw()))),
        )
    } else {
        names.get_copy(Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).name)(node.raw())))
    }
}

pub unsafe fn embedder_graph_node_type(node: Ptr<EmbedderGraphNode>) -> HeapEntryType {
    if ((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).is_root_node)(node.raw()) {
        HeapEntryType::Synthetic
    } else {
        HeapEntryType::Native
    }
}

impl EmbedderGraphEntriesAllocator {
    pub unsafe fn allocate_entry(&self, ptr: Ptr<rt::c_void>) -> Ptr<HeapEntry> {
        let node = ptr.cast::<EmbedderGraphNode>();
        let size: usize = ((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).size_in_bytes)(node.raw());
        let mut lookup_address =
            Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).get_native_object)(node.raw())).raw() as usize;
        let mut accessed = MarkEntryAccessed::Yes;
        let mut is_native_object = IsNativeObject::No;
        if lookup_address == 0 {
            // If there is not a native object associated with this embedder object,
            // then request the address of the embedder object.
            lookup_address =
                Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).get_address)(node.raw())).raw() as usize;
            is_native_object = IsNativeObject::Yes;
        }
        if lookup_address == 0 {
            // If the Node implementation did not provide either a native address or an
            // embedder address, then use the address of the Node itself for the lookup.
            // In this case, we'll set the "accessed" flag on the newly created
            // HeapEntry to false, to indicate that this entry should not persist for
            // future snapshots.
            lookup_address = node.raw() as usize;
            accessed = MarkEntryAccessed::No;
        }
        let id = self.heap_object_map.find_or_add_entry(lookup_address, 0, accessed, is_native_object);
        let mut name = embedder_graph_node_name(self.names, node);
        if strcmp(name.raw(), c"Window".as_ptr()) == 0 {
            // The name "Window" is confusing in the heap snapshot, as many JS objects
            // also have this name. To clearly mark the oilpan object, we append "
            // (cppgc)" to the name.
            // Note that the string "Window" that arrives here originates from generated
            // bindings code, so even though it is not nice to change the name here,
            // changing the name somewhere else is more complex.
            name = c"Window (cppgc)".p();
        }
        let heap_entry = self.snapshot.add_entry(embedder_graph_node_type(node), name, id, size as i32 as usize, 0);
        heap_entry.set_detachedness(NodeDetachedness::from_raw(
            ((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).get_detachedness)(node.raw())
        ));
        heap_entry
    }
}

impl NativeObjectsExplorer {
    pub unsafe fn merge_node_into_entry(
        &self,
        entry: Ptr<HeapEntry>,
        original_node: Ptr<EmbedderGraphNode>,
        wrapper_node: Ptr<EmbedderGraphNode>,
    ) {
        // The wrapper node may be an embedder node (for testing purposes) or a V8
        // node (production code).
        if !((*wrapper_node.cast::<Ptr<EmbedderGraphNodeVtable>>()).is_embedder_node)(wrapper_node.raw()) {
            // For V8 nodes only we can add a lookup.
            let v8_node = wrapper_node.cast::<V8NodeImpl>();
            let object = v8_node.get_object();
            if !Ptr::new(((*original_node.cast::<Ptr<EmbedderGraphNodeVtable>>()).get_native_object)(
                original_node.raw(),
            ))
            .is_null()
            {
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
                self.heap_object_map.add_merged_native_entry(
                    Ptr::new(((*original_node.cast::<Ptr<EmbedderGraphNodeVtable>>()).get_native_object)(
                        original_node.raw(),
                    )),
                    heap_object.address(),
                );
            }
        }
        entry.set_detachedness(NodeDetachedness::from_raw(
            ((*original_node.cast::<Ptr<EmbedderGraphNodeVtable>>()).get_detachedness)(original_node.raw())
        ));
        entry.set_name(HeapSnapshotGenerator::merge_names(
            self.names,
            embedder_graph_node_name(self.names, original_node),
            entry.name(),
        ));
        entry.set_type(embedder_graph_node_type(original_node));
        entry.add_self_size(((*original_node.cast::<Ptr<EmbedderGraphNodeVtable>>()).size_in_bytes)(
            original_node.raw(),
        ));
    }

    /// Returns an entry for a given node, where node may be a V8 node or an
    /// embedder node. Returns the coresponding wrapper node if present.
    pub unsafe fn entry_for_embedder_graph_node(&self, mut node: Ptr<EmbedderGraphNode>) -> Ptr<HeapEntry> {
        // Return the entry for the wrapper node if present.
        if !Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).wrapper_node)(node.raw())).is_null() {
            node = Ptr::new(((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).wrapper_node)(node.raw()));
        }
        // Node is EmbedderNode.
        if ((*node.cast::<Ptr<EmbedderGraphNodeVtable>>()).is_embedder_node)(node.raw()) {
            return self.generator.find_or_add_entry(node.cast(), self.embedder_graph_entries_allocator.get());
        }
        // Node is V8NodeImpl.
        let object = node.cast::<V8NodeImpl>().get_object();
        if is_smi_object(object) {
            return Ptr::null();
        }
        let entry = self
            .generator
            .find_entry(Ptr::new(cast::<Object, Object, _, TaggedObject>(object).ptr() as *mut rt::c_void));
        entry
    }

    pub unsafe fn iterate_and_extract_references(&self, generator: Ptr<HeapSnapshotGenerator>) -> bool {
        self.m().generator = generator;
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Native objects can be replaced while their JS wrapper survives.
        // Rebuild these associations each snapshot instead of retaining
        // stale native addresses for live wrapper entries.
        self.heap_object_map.clear_merged_native_entries();
        {
            let a = CppHeap::from(self.isolate.heap_mut().cpp_heap());
            let generator_2 = self.generator;
            rt::object!(FlatHashSetJSObject, t = self.generator.take_cpp_heap_wrappers());
            CppGraphBuilder::run(a, generator_2, t);
        }
        if V8_FLAGS.heap_profiler_use_embedder_graph.to_value()
            && self.snapshot.profiler().has_build_embedder_graph_callback()
        {
            rt::scoped!(EmbedderGraphImpl, graph = EmbedderGraphImpl::new());
            self.snapshot.profiler().build_embedder_graph(self.isolate, graph.p().cast());
            let range = graph.nodes();
            for node in rt::each(range.begin().__i, range.end().__i) {
                // Only add embedder nodes as V8 nodes have been added already by the
                // V8HeapExplorer.
                let object = node.arrow();
                if !((*object.cast::<Ptr<EmbedderGraphNodeVtable>>()).is_embedder_node)(object.raw()) {
                    continue;
                }
                let entry = self.entry_for_embedder_graph_node(node.get());
                if !entry.is_null() {
                    let object_2 = node.arrow();
                    if ((*object_2.cast::<Ptr<EmbedderGraphNodeVtable>>()).is_root_node)(object_2.raw()) {
                        self.snapshot.gc_roots().set_indexed_auto_index_reference(
                            HeapGraphEdgeType::Element,
                            entry,
                            self.generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                    let object_3 = node.arrow();
                    if !Ptr::new(((*object_3.cast::<Ptr<EmbedderGraphNodeVtable>>()).wrapper_node)(object_3.raw()))
                        .is_null()
                    {
                        self.merge_node_into_entry(entry, node.get(), {
                            let object_4 = node.arrow();
                            Ptr::new(((*object_4.cast::<Ptr<EmbedderGraphNodeVtable>>()).wrapper_node)(object_4.raw()))
                        });
                    }
                }
            }
            // Fill edges of the graph.
            let range_2 = graph.edges();
            for edge in rt::each(range_2.begin().__i, range_2.end().__i) {
                // |from| and |to| can be nullptr if the corresponding node is a V8 node
                // pointing to a Smi.
                let from = self.entry_for_embedder_graph_node(edge.from);
                if from.is_null() {
                    continue;
                }
                let to = self.entry_for_embedder_graph_node(edge.to);
                if to.is_null() {
                    continue;
                }
                if edge.is_weak {
                    if edge.name.is_null() {
                        // Unlike Element the edge type Weak requires a name, so we use
                        // set_named_auto_index_reference here to create a name for the index.
                        from.set_named_auto_index_reference(
                            HeapGraphEdgeType::Weak,
                            Ptr::null(),
                            to,
                            self.names,
                            self.generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    } else {
                        from.set_named_reference(
                            HeapGraphEdgeType::Weak,
                            self.names.get_copy(edge.name),
                            to,
                            self.generator,
                            ReferenceVerification::OffHeapPointer,
                        );
                    }
                } else if edge.name.is_null() {
                    from.set_indexed_auto_index_reference(
                        HeapGraphEdgeType::Element,
                        to,
                        self.generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                } else {
                    from.set_named_reference(
                        HeapGraphEdgeType::Internal,
                        self.names.get_copy(edge.name),
                        to,
                        self.generator,
                        ReferenceVerification::OffHeapPointer,
                    );
                }
            }
            self.snapshot.set_extra_native_bytes(graph.native_size());
        }
        self.m().generator = Ptr::null();
        true
    }
}

impl HeapSnapshotGenerator {
    pub unsafe fn progress_report(&self, force: bool) -> bool {
        let progress_report_granularity: i32 = 10000;
        if !self.control.is_null() && (force || self.progress_counter % progress_report_granularity as u32 == 0) {
            return matches!(
                ControlOption::from_raw(((*self.control.cast::<Ptr<ActivityControlVtable>>()).report_progress_value)(
                    self.control.raw(),
                    self.progress_counter,
                    self.progress_total
                )),
                ControlOption::Continue
            );
        }
        true
    }
}
