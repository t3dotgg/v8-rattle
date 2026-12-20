// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-snapshot.cc, src/heap/cppgc-js/cpp-snapshot.h

use crate::imports::strcmp;
use crate::include::{v8_cppgc, v8_isolate};
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::internal::persistent_node::{
    CrossThreadPersistentRegion, PersistentRegionBase, PersistentRegionLock,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{RootVisitor, Visitor, VisitorVtable};
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::NodeDetachedness;
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::include::v8_value::Value;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::api::api::Utils;
use crate::src::base::logging::check_not_null;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::traced_handles::{ConservativeTracedHandlesNodeScanner, TracedNode};
use crate::src::heap::base::stack::{Stack, StackVisitor, StackVisitorVtable};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_visitor::{HeapVisitor, VisitHeapObjectHeader};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, RootVisitorBase, VisitorFactory};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::heap_object::{HeapObject, is_js_api_wrapper_object, is_js_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{KeyEqualSafe, Object, ObjectHasher};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntryType, HeapGraphEdgeType, HeapObjectsMap, HeapSnapshot, HeapSnapshotGenerator, IsNativeObject,
    MarkEntryAccessed, ReferenceVerification,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapHeapEntryHeapObjectHeader, FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapTraceDescriptor,
    FlatHashMapWrapperInfo,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetHeapObjectHeader, FlatHashSetJSObject, FlatHashSetPolicy,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHeapObjectHeaderHeapEntry, RawHashSetIteratorHeapObjectHeaderTraceDescriptor,
    RawHashSetIteratorHeapObjectHeaderWrapperInfo, RawHashSetIteratorJSObject, RawHashSetJSObject, eq_const_iterator_2,
    ne, ne_4, ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator, raw_hash_set_iterator,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGraphBuilder {
    pub _empty: u8,
}

pub static EPHEMERON_EDGE_NAME: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"part of key -> value pair in ephemeron table"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentScope {
    pub entry: *mut HeapEntry,
    pub type_: ParentScopeType,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParentScopeType {
    Regular,
    Root,
}

impl ParentScope {
    #[inline]
    pub unsafe fn new(entry: *mut HeapEntry, type_: ParentScopeType) -> Self { Self { entry, type_ } }

    #[inline]
    pub unsafe fn entry(self) -> *mut HeapEntry { self.entry }
}

pub unsafe fn extract_embedder_data_backref(
    isolate: *mut Isolate,
    cpp_heap: *mut CppHeap,
    v8_value: Local<Data>,
) -> *mut rt::c_void {
    if !(Data::is_value(Local::<Data>::arrow(&raw const v8_value))
        && Value::is_object(Local::<Value>::arrow(&v8_value.as_value())))
    {
        return std::ptr::null_mut::<rt::c_void>();
    }
    let v8_object = Utils::open_direct_handle_data(Local::<Data>::deref(&raw const v8_value));
    if !is_js_object(v8_object.deref_object())
        || !JSObject::may_have_embedder_fields(
            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(v8_object.deref_object()).arrow(),
        )
    {
        return std::ptr::null_mut::<rt::c_void>();
    }
    let js_object = cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(v8_object.deref_object());
    // Not every object that can have embedder fields is actually a JSApiWrapper.
    if !is_js_api_wrapper_object(js_object.base) {
        return std::ptr::null_mut::<rt::c_void>();
    }
    // Wrapper using cpp_heap_wrappable field.
    CppHeapObjectWrapper::from_js_object(js_object)
        .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate), ANY_CPP_HEAP_POINTER)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGraphBuilderImpl {
    pub cpp_heap: *mut CppHeap,
    pub generator: *mut HeapSnapshotGenerator,
    pub snapshot: *mut HeapSnapshot,
    pub names: *mut StringsStorage,
    pub heap_object_map: *mut HeapObjectsMap,
    pub nodes: FlatHashMapHeapEntryHeapObjectHeader,
    pub weak_containers: FlatHashMapTraceDescriptor,
    pub objects_reachable_from_stack: FlatHashSetHeapObjectHeader,
    pub cpp_heap_wrappers: FlatHashSetJSObject,
    pub wrapper_map: FlatHashMapWrapperInfo,
    pub pre_pass_done: bool,
}

impl CppGraphBuilderImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlatHashMapWrapperInfo::destroy::<32>(&raw mut (*this).wrapper_map);
        FlatHashSetJSObject::destroy_2::<0>(&raw mut (*this).cpp_heap_wrappers);
        FlatHashSetHeapObjectHeader::destroy(&raw mut (*this).objects_reachable_from_stack);
        FlatHashMapTraceDescriptor::destroy::<24>(&raw mut (*this).weak_containers);
        FlatHashMapHeapEntryHeapObjectHeader::destroy::<16>(&raw mut (*this).nodes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperInfo {
    pub entry: *mut HeapEntry,
    pub v8_object: TaggedHeapObject,
    pub detachedness: NodeDetachedness,
}

impl CppGraphBuilderImpl {
    #[inline]
    pub unsafe fn record_wrapper(this: *mut Self, mut header: *const HeapObjectHeader, mut info: WrapperInfo) {
        raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>::emplace::<
            *mut *const HeapObjectHeader,
            WrapperInfo,
            *mut *const HeapObjectHeader,
            *mut WrapperInfo,
            (),
        >(&raw mut (*this).wrapper_map.base.base, &raw mut header, &raw mut info);
    }

    #[inline]
    pub unsafe fn get_weak_container_trace_descriptor(
        this: *const Self,
        header: *const HeapObjectHeader,
    ) -> *const TraceDescriptor {
        let it = raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>::find::<
            *const HeapObjectHeader,
            map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
            pair<*const HeapObjectHeader, TraceDescriptor>,
            FlatHashMapPolicyBase,
            HashEqHash<*const HeapObjectHeader>,
        >(&raw const (*this).weak_containers.base.base, &{ header });
        if eq_const_iterator_2::<
            FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
            map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
        >(
            &raw const it,
            &raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>::end::<
                map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
            >(&raw const (*this).weak_containers.base.base),
        ) {
            std::ptr::null::<TraceDescriptor>()
        } else {
            &raw const (*raw_hash_set_const_iterator::<RawHashSetIteratorHeapObjectHeaderTraceDescriptor>::arrow::<
                *const HeapObjectHeader,
                TraceDescriptor,
            >(&raw const it))
            .second
        }
    }

    #[inline]
    pub unsafe fn is_reachable_from_stack(this: *const Self, header: *const HeapObjectHeader) -> bool {
        ne_const_iterator::<raw_hash_set_iterator<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>>(
            &raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::find::<
                *const HeapObjectHeader,
                *const HeapObjectHeader,
                *const HeapObjectHeader,
                FlatHashSetPolicy<*const HeapObjectHeader>,
                HashEqHash<*const HeapObjectHeader>,
            >(&raw const (*this).objects_reachable_from_stack.base, &{ header }),
            &raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::end::<*const HeapObjectHeader>(
                &raw const (*this).objects_reachable_from_stack.base,
            ),
        )
    }

    #[inline]
    pub unsafe fn add_root_node(this: *mut Self, name: *const i8) -> *mut HeapEntry {
        let id = HeapObjectsMap::get_next_id((*this).heap_object_map);
        let entry = HeapSnapshot::add_entry(
            (*this).snapshot,
            HeapEntryType::Synthetic,
            StringsStorage::get_copy((*this).names, name),
            id,
            0,
            0,
        );
        HeapEntry::set_indexed_auto_index_reference(
            HeapSnapshot::gc_roots((*this).snapshot),
            HeapGraphEdgeType::Element,
            entry,
            (*this).generator,
            ReferenceVerification::OffHeapPointer,
        );
        entry
    }

    #[inline]
    pub unsafe fn add_node(this: *mut Self, header: *const HeapObjectHeader) -> *mut HeapEntry {
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
        let lookup_address = header as usize;
        let id = HeapObjectsMap::find_or_add_entry(
            (*this).heap_object_map,
            lookup_address,
            0,
            MarkEntryAccessed::Yes,
            IsNativeObject::Yes,
        );
        let mut name = HeapObjectHeader::get_name(header).value;
        if strcmp(name, c"Window".as_ptr()) == 0 {
            name = c"Window (cppgc)".as_ptr();
        }
        HeapSnapshot::add_entry(
            (*this).snapshot,
            HeapEntryType::Native,
            StringsStorage::get_copy((*this).names, name),
            id,
            size,
            0,
        )
    }

    #[inline]
    pub unsafe fn get_or_create_node(this: *mut Self, header: *const HeapObjectHeader) -> *mut HeapEntry {
        let it = raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>::find_mut::<
            *const HeapObjectHeader,
            map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
            pair<*const HeapObjectHeader, *mut HeapEntry>,
            FlatHashMapPolicyBase,
            HashEqHash<*const HeapObjectHeader>,
        >(&raw mut (*this).nodes.base.base, &{ header });
        if ne::<
            FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>,
            map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
        >(
            &raw const it,
            &raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>::end_mut::<
                map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
            >(&raw mut (*this).nodes.base.base),
        ) {
            return (*RawHashSetIteratorHeapObjectHeaderHeapEntry::arrow(&raw const it)).second;
        }
        let w_it = raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>::find_mut::<
            *const HeapObjectHeader,
            map_slot_type<*const HeapObjectHeader, WrapperInfo>,
            pair<*const HeapObjectHeader, WrapperInfo>,
            FlatHashMapPolicyBase,
            HashEqHash<*const HeapObjectHeader>,
        >(&raw mut (*this).wrapper_map.base.base, &{ header });
        let entry: *mut HeapEntry;
        if ne::<
            FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>,
            map_slot_type<*const HeapObjectHeader, WrapperInfo>,
        >(
            &raw const w_it,
            &raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>::end_mut::<
                map_slot_type<*const HeapObjectHeader, WrapperInfo>,
            >(&raw mut (*this).wrapper_map.base.base),
        ) {
            entry = (*RawHashSetIteratorHeapObjectHeaderWrapperInfo::arrow(&raw const w_it)).second.entry;
            let cpp_name = StringsStorage::get_copy((*this).names, HeapObjectHeader::get_name(header).value);
            HeapEntry::set_name(
                entry,
                HeapSnapshotGenerator::merge_names((*this).names, cpp_name, HeapEntry::name(entry)),
            );
            HeapEntry::set_type(entry, HeapEntryType::Native);
            HeapEntry::add_self_size(
                entry,
                HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
            );
            HeapEntry::set_detachedness(
                entry,
                (*RawHashSetIteratorHeapObjectHeaderWrapperInfo::arrow(&raw const w_it)).second.detachedness,
            );
            HeapObjectsMap::add_merged_native_entry(
                (*this).heap_object_map,
                header as *mut rt::c_void,
                (*RawHashSetIteratorHeapObjectHeaderWrapperInfo::arrow(&raw const w_it)).second.v8_object.address(),
            );
        } else {
            entry = Self::add_node(this, header);
        }
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>>::index::<
            *const HeapObjectHeader,
            *mut HeapEntry,
            *const HeapObjectHeader,
            RawHashSetIteratorHeapObjectHeaderHeapEntry,
            *const HeapObjectHeader,
        >(&raw mut (*this).nodes.base, &mut { header }) = entry;
        entry
    }

    #[inline]
    pub unsafe fn add_edge(
        this: *mut Self,
        parent: *const ParentScope,
        header: *const HeapObjectHeader,
        edge_name: string_view,
    ) {
        let child_entry = Self::get_or_create_node(this, header);
        if !edge_name.empty() {
            HeapEntry::set_named_reference(
                (*parent).entry(),
                HeapGraphEdgeType::Internal,
                StringsStorage::get_copy(
                    (*this).names,
                    string::c_str(&rt::scoped(string::with_t(edge_name, rt::zeroed!(allocator<i8>))).0),
                ),
                child_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            HeapEntry::set_indexed_auto_index_reference(
                (*parent).entry(),
                HeapGraphEdgeType::Element,
                child_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn add_weak_edge(
        this: *mut Self,
        parent: *const ParentScope,
        header: *const HeapObjectHeader,
        edge_name: string_view,
    ) {
        let child_entry = Self::get_or_create_node(this, header);
        if !edge_name.empty() {
            HeapEntry::set_named_reference(
                (*parent).entry(),
                HeapGraphEdgeType::Weak,
                StringsStorage::get_copy(
                    (*this).names,
                    string::c_str(&rt::scoped(string::with_t(edge_name, rt::zeroed!(allocator<i8>))).0),
                ),
                child_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            // Unlike Element the edge type Weak requires a name, so we use
            // set_named_auto_index_reference here to create a name for the index.
            HeapEntry::set_named_auto_index_reference(
                (*parent).entry(),
                HeapGraphEdgeType::Weak,
                std::ptr::null::<i8>(),
                child_entry,
                (*this).names,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn add_ephemeron_edge(
        this: *mut Self,
        table_scope: ParentScope,
        key_scope: ParentScope,
        value_header: *const HeapObjectHeader,
    ) {
        let key = key_scope.entry();
        let table = table_scope.entry();
        let value = Self::get_or_create_node(this, value_header);
        HeapSnapshotGenerator::create_ephemeron_edges((*this).generator, table, key, value);
    }

    #[inline]
    pub unsafe fn add_edge_traced_reference_base(
        this: *mut Self,
        parent: *const ParentScope,
        ref_: *const TracedReferenceBase,
        edge_name: string_view,
    ) {
        let v8_data = TracedReferenceBase::get(ref_, CppHeap::isolate((*this).cpp_heap) as *mut v8_isolate::Isolate);
        if v8_data.base.base.is_empty() {
            return;
        }
        let object = Utils::open_direct_handle_data(Local::<Data>::deref(&raw const v8_data));
        if object.is_null() || is_smi_object(object.deref_object()) {
            return;
        }
        let v8_entry =
            HeapSnapshotGenerator::find_entry((*this).generator, object.deref_object().base.ptr() as *mut rt::c_void);
        if v8_entry.is_null() {
            return;
        }
        if !edge_name.empty() {
            HeapEntry::set_named_reference(
                (*parent).entry(),
                HeapGraphEdgeType::Internal,
                StringsStorage::get_copy(
                    (*this).names,
                    string::c_str(&rt::scoped(string::with_t(edge_name, rt::zeroed!(allocator<i8>))).0),
                ),
                v8_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            HeapEntry::set_indexed_auto_index_reference(
                (*parent).entry(),
                HeapGraphEdgeType::Element,
                v8_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn add_root_edge(
        this: *mut Self,
        root: *mut HeapEntry,
        child_header: *const HeapObjectHeader,
        edge_name: *mut string,
    ) {
        let child_entry = Self::get_or_create_node(this, child_header);
        if !string::empty(edge_name) {
            HeapEntry::set_named_reference(
                root,
                HeapGraphEdgeType::Internal,
                StringsStorage::get_copy((*this).names, string::c_str(edge_name)),
                child_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            HeapEntry::set_indexed_auto_index_reference(
                root,
                HeapGraphEdgeType::Element,
                child_entry,
                (*this).generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn cpp_heap(this: *mut Self) -> *mut CppHeap { (*this).cpp_heap }

    #[inline]
    pub unsafe fn generator(this: *mut Self) -> *mut HeapSnapshotGenerator { (*this).generator }
}

impl rt::Destroy for CppGraphBuilderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGraphBuilderImpl) { CppGraphBuilderImpl::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingVisitor {
    pub base: JSVisitor,
    pub graph_builder: *mut CppGraphBuilderImpl,
    pub parent_scope: *const ParentScope,
    pub edge_name: string,
}

impl GraphBuildingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).edge_name);
        JSVisitor::destroy(this as *mut JSVisitor);
    }

    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, parent_scope: *const ParentScope) -> Self {
        let mut this = Self {
            base: JSVisitor::new(VisitorFactory::create_key()),
            graph_builder,
            parent_scope,
            edge_name: string::new(),
        };
        this.base.base.vptr = rt::table!(GRAPH_BUILDING_VISITOR_VTABLE);
        this
    }

    /// C++ handling.
    #[inline]
    pub unsafe fn visit_void(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor) {
        CppGraphBuilderImpl::add_edge(
            (*this).graph_builder,
            (*this).parent_scope,
            HeapObjectHeader::from_object(desc.base_object_payload),
            string::to_string_view(&raw const (*this).edge_name),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak(
        this: *mut Self,
        p1: *const rt::c_void,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: *const rt::c_void,
    ) {
        CppGraphBuilderImpl::add_weak_edge(
            (*this).graph_builder,
            (*this).parent_scope,
            HeapObjectHeader::from_object(desc.base_object_payload),
            string::to_string_view(&raw const (*this).edge_name),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        p1: *const rt::c_void,
        strong_desc: TraceDescriptor,
        p3: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: *const rt::c_void,
    ) {
        let container_header = HeapObjectHeader::from_object(strong_desc.base_object_payload);
        // Add an edge from the object holding the weak container to the weak
        // container itself.
        CppGraphBuilderImpl::add_edge(
            (*this).graph_builder,
            (*this).parent_scope,
            container_header,
            string::to_string_view(&raw const (*this).edge_name),
        );
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
        let key_header = HeapObjectHeader::from_object(key);
        let key_entry = CppGraphBuilderImpl::get_or_create_node((*this).graph_builder, key_header);
        let key_scope = ParentScope::new(key_entry, ParentScopeType::Regular);
        if value_desc.base_object_payload.is_null() {
            // Value does not represent an actual GarbageCollected object but rather
            // should be traced eagerly.
            rt::scoped!(Self, key_visitor = Self::new((*this).graph_builder, &raw const key_scope));
            Self::set_edge_name(&raw mut key_visitor, *EPHEMERON_EDGE_NAME.p());
            rt::known(value_desc.callback)(&raw mut key_visitor.base.base, value);
            return;
        }
        // Regular path where both key and value are GarbageCollected objects.
        let value_header = HeapObjectHeader::from_object(value);
        CppGraphBuilderImpl::add_ephemeron_edge((*this).graph_builder, *(*this).parent_scope, key_scope, value_header);
    }

    /// JS handling.
    #[inline]
    pub unsafe fn visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        CppGraphBuilderImpl::add_edge_traced_reference_base(
            (*this).graph_builder,
            (*this).parent_scope,
            ref_,
            string::to_string_view(&raw const (*this).edge_name),
        );
    }

    #[inline]
    pub unsafe fn set_edge_name(this: *mut Self, edge_name: string_view) {
        string::assign_2(&raw mut (*this).edge_name, edge_name);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingVisitorVtable {
    pub destroy: unsafe fn(*mut GraphBuildingVisitor),
    pub delete: unsafe fn(*mut GraphBuildingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut GraphBuildingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const GraphBuildingVisitor) -> bool,
    pub visit: unsafe fn(*mut GraphBuildingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut GraphBuildingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut GraphBuildingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut GraphBuildingVisitor, *const TracedReferenceBase),
}

impl rt::Destroy for GraphBuildingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuildingVisitor) { GraphBuildingVisitor::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static GRAPH_BUILDING_VISITOR_VTABLE: rt::Const<(rt::VTable<GraphBuildingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphBuildingVisitorVtable {
            destroy: GraphBuildingVisitor::destroy,
            delete: |p0| unsafe {
                GraphBuildingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: GraphBuildingVisitor::visit_void,
            visit_weak: GraphBuildingVisitor::visit_weak,
            visit_ephemeron: GraphBuildingVisitor::visit_ephemeron,
            visit_weak_container: GraphBuildingVisitor::visit_weak_container,
            handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_2: GraphBuildingVisitor::visit,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassVisitor {
    pub base: JSVisitor,
    pub graph_builder: *mut CppGraphBuilderImpl,
    pub isolate: *mut Isolate,
    pub current_header: *const HeapObjectHeader,
}

impl PrePassVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSVisitor::destroy(this as *mut JSVisitor); }

    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: JSVisitor::new(VisitorFactory::create_key()),
            graph_builder,
            isolate,
            current_header: std::ptr::null::<HeapObjectHeader>(),
        };
        this.base.base.vptr = rt::table!(PRE_PASS_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn set_current_header(this: *mut Self, header: *const HeapObjectHeader) {
        (*this).current_header = header;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        p1: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: *const rt::c_void,
    ) {
        if strong_desc.base_object_payload.is_null() {
            return;
        }
        CppGraphBuilderImpl::record_weak_container(
            (*this).graph_builder,
            HeapObjectHeader::from_object(strong_desc.base_object_payload),
            weak_desc,
        );
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        let v8_data = TracedReferenceBase::get(ref_, (*this).isolate as *mut v8_isolate::Isolate);
        if v8_data.base.base.is_empty() {
            return;
        }
        let back_ref = extract_embedder_data_backref(
            (*this).isolate,
            CppGraphBuilderImpl::cpp_heap((*this).graph_builder),
            v8_data,
        );
        if back_ref.is_null() {
            return;
        }
        let back_header = HeapObjectHeader::from_object_mut(back_ref);
        if back_header as *const HeapObjectHeader != (*this).current_header {
            return;
        }
        let object = Utils::open_direct_handle_data(Local::<Data>::deref(&raw const v8_data));
        if object.is_null() || is_smi_object(object.deref_object()) {
            return;
        }
        let v8_entry = HeapSnapshotGenerator::find_entry(
            CppGraphBuilderImpl::generator((*this).graph_builder),
            object.deref_object().base.ptr() as *mut rt::c_void,
        );
        if v8_entry.is_null() {
            return;
        }
        let mut detachedness = NodeDetachedness::Unknown;
        let profiler = Heap::heap_profiler(Isolate::heap_mut((*this).isolate));
        if HeapProfiler::has_get_detachedness_callback(profiler)
            && Data::is_value(Local::<Data>::arrow(&raw const v8_data))
        {
            detachedness = HeapProfiler::get_detachedness(profiler, v8_data.as_value(), 0);
        }
        CppGraphBuilderImpl::record_wrapper(
            (*this).graph_builder,
            (*this).current_header,
            WrapperInfo {
                entry: v8_entry,
                v8_object: cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object.deref_object()),
                detachedness,
            },
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassVisitorVtable {
    pub destroy: unsafe fn(*mut PrePassVisitor),
    pub delete: unsafe fn(*mut PrePassVisitor),
    pub register_weak_callback:
        unsafe fn(*mut PrePassVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const PrePassVisitor) -> bool,
    pub visit: unsafe fn(*mut PrePassVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut PrePassVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut PrePassVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut PrePassVisitor, *const TracedReferenceBase),
}

#[cfg(not(feature = "libv8.so"))]
pub static PRE_PASS_VISITOR_VTABLE: rt::Const<(rt::VTable<PrePassVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrePassVisitorVtable {
        destroy: PrePassVisitor::destroy,
        delete: |p0| unsafe {
            PrePassVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
        visit: |p0, p1, p2| unsafe { Visitor::visit(p0 as *mut Visitor, p1, p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0 as *mut Visitor, p1, p2, p3, p4) },
        visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
        visit_weak_container: PrePassVisitor::visit_weak_container,
        handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
        visit_2: PrePassVisitor::visit,
    },
},));

/// Pre-pass to discover wrappers and weak containers before building edges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassIterator {
    pub visitor: PrePassVisitor,
}

impl PrePassIterator {
    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, isolate: *mut Isolate) -> Self {
        Self { visitor: PrePassVisitor::new(graph_builder, isolate) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        if HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        PrePassVisitor::set_current_header(&raw mut (*this).visitor, header);
        HeapObjectHeader::trace_impl::<{ AccessMode::NonAtomic as u8 }>(header, &raw mut (*this).visitor.base.base);
        PrePassVisitor::set_current_header(&raw mut (*this).visitor, std::ptr::null::<HeapObjectHeader>());
        true
    }
}

rt::forward!(PrePassIterator as VisitHeapObjectHeader: visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool = Self::visit_heap_object_header);

/// Iterating live objects to create nodes and add edges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectsIterator {
    pub graph_builder: *mut CppGraphBuilderImpl,
}

impl LiveObjectsIterator {
    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl) -> Self { Self { graph_builder } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        if HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(header) {
            // TODO(mlippautz): Handle in-construction objects.
            return true;
        }
        let entry = CppGraphBuilderImpl::get_or_create_node((*this).graph_builder, header);
        let parent_scope = ParentScope::new(entry, ParentScopeType::Regular);
        rt::scoped!(
            GraphBuildingVisitor,
            object_visitor = GraphBuildingVisitor::new((*this).graph_builder, &raw const parent_scope)
        );
        let weak_desc = CppGraphBuilderImpl::get_weak_container_trace_descriptor((*this).graph_builder, header);
        if !weak_desc.is_null() && !CppGraphBuilderImpl::is_reachable_from_stack((*this).graph_builder, header) {
            // For WeakContainers we call the weak tracing method if available.
            // WeakContainer do not need to have a callback, see
            // process_weak_container() in cppgc/marking-state.h.
            if (*weak_desc).callback.is_some() {
                rt::known((*weak_desc).callback)(&raw mut object_visitor.base.base, (*weak_desc).base_object_payload);
            }
        } else {
            // For all other cases we call the regular Trace() method on that object.
            // This is the default case.
            HeapObjectHeader::trace_impl::<{ AccessMode::NonAtomic as u8 }>(header, &raw mut object_visitor.base.base);
        }
        true
    }
}

rt::forward!(LiveObjectsIterator as VisitHeapObjectHeader: visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool = Self::visit_heap_object_header);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingRootVisitor {
    pub base: RootVisitorBase,
    pub graph_builder: *mut CppGraphBuilderImpl,
    pub parent_scope: *const ParentScope,
}

impl GraphBuildingRootVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitorBase::destroy(this as *mut RootVisitorBase); }

    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, parent_scope: *const ParentScope) -> Self {
        let mut this = Self { base: RootVisitorBase::new(), graph_builder, parent_scope };
        this.base.base.vptr = rt::table!(GRAPH_BUILDING_ROOT_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor, loc: SourceLocation) {
        CppGraphBuilderImpl::add_root_edge_source_location(
            (*this).graph_builder,
            (*(*this).parent_scope).entry(),
            HeapObjectHeader::from_object(desc.base_object_payload),
            loc,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingRootVisitorVtable {
    pub destroy: unsafe fn(*mut GraphBuildingRootVisitor),
    pub delete: unsafe fn(*mut GraphBuildingRootVisitor),
    pub visit_root: unsafe fn(*mut GraphBuildingRootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut GraphBuildingRootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static GRAPH_BUILDING_ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<GraphBuildingRootVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphBuildingRootVisitorVtable {
            destroy: GraphBuildingRootVisitor::destroy,
            delete: |p0| unsafe {
                GraphBuildingRootVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root: |p0, p1, p2, p3| unsafe {
                GraphBuildingRootVisitor::visit_root(p0, p1, p2, rt::same_bytes(p3))
            },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                RootVisitor::visit_weak_root(p0 as *mut RootVisitor, p1, p2, p3, p4, rt::same_bytes(p5))
            },
        },
    },));

impl CppGraphBuilderImpl {
    pub unsafe fn construct(
        this: *mut Self,
        cpp_heap: *mut CppHeap,
        generator: *mut HeapSnapshotGenerator,
        cpp_heap_wrappers: *mut FlatHashSetJSObject,
    ) {
        (*this).cpp_heap = cpp_heap;
        (*this).generator = generator;
        (*this).snapshot = HeapSnapshotGenerator::snapshot(generator);
        (*this).names = HeapProfiler::names(HeapSnapshot::profiler((*this).snapshot));
        (*this).heap_object_map = HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot));
        (*this).nodes = FlatHashMapHeapEntryHeapObjectHeader::new();
        (*this).weak_containers = FlatHashMapTraceDescriptor::new();
        (*this).objects_reachable_from_stack = FlatHashSetHeapObjectHeader::new();
        (*this).cpp_heap_wrappers = FlatHashSetJSObject::new_move::<false, (), (), (), false>(cpp_heap_wrappers);
        (*this).wrapper_map = FlatHashMapWrapperInfo::new();
        (*this).pre_pass_done = false;
    }

    pub unsafe fn record_object_reachable_from_stack(this: *mut Self, header: *const HeapObjectHeader) {
        raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::insert_heap_object_header(
            &raw mut (*this).objects_reachable_from_stack.base,
            header,
        );
    }

    pub unsafe fn record_weak_container(
        this: *mut Self,
        header: *const HeapObjectHeader,
        mut weak_desc: TraceDescriptor,
    ) {
        raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>>::emplace::<
            *mut *const HeapObjectHeader,
            TraceDescriptor,
            *const HeapObjectHeader,
            *mut TraceDescriptor,
            (),
        >(&raw mut (*this).weak_containers.base.base, &mut { header }, &raw mut weak_desc);
    }

    pub unsafe fn add_root_edge_source_location(
        this: *mut Self,
        root: *mut HeapEntry,
        header: *const HeapObjectHeader,
        loc: SourceLocation,
    ) {
        {
            rt::temp!(t, string);
            SourceLocation::to_string(t.p(), &raw const loc);
            Self::add_root_edge(this, root, header, t.live());
        }
    }

    pub unsafe fn record_traced_reference_on_stack(this: *mut Self, root: *mut HeapEntry, object: TaggedHeapObject) {
        let v8_entry = HeapSnapshotGenerator::find_entry((*this).generator, object.base.ptr() as *mut rt::c_void);
        if v8_entry.is_null() {
            return;
        }
        HeapEntry::set_indexed_auto_index_reference(
            root,
            HeapGraphEdgeType::Element,
            v8_entry,
            (*this).generator,
            ReferenceVerification::OffHeapPointer,
        );
    }

    pub unsafe fn add_edge_for_cpp_heap_wrapper(this: *mut Self, object: TaggedUnion<UnionCppGCManagedBase>) {
        let cpp_object = CppHeapObjectWrapper::from(object).get_cpp_heap_wrappable(
            IsolateForPointerCompression::new(CppHeap::isolate((*this).cpp_heap)),
            ANY_CPP_HEAP_POINTER,
        );
        if cpp_object.is_null() {
            return;
        }
        let header = HeapObjectHeader::from_object_mut(cpp_object);
        let it = raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>::find_mut::<
            *mut HeapObjectHeader,
            map_slot_type<*const HeapObjectHeader, WrapperInfo>,
            (),
            (),
            HashEqHash<*const HeapObjectHeader>,
        >(&raw mut (*this).wrapper_map.base.base, &{ header });
        if ne::<
            FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>,
            map_slot_type<*const HeapObjectHeader, WrapperInfo>,
        >(
            &raw const it,
            &raw_hash_set_2::<FlatHashMapPolicy<*const HeapObjectHeader, WrapperInfo>>::end_mut::<
                map_slot_type<*const HeapObjectHeader, WrapperInfo>,
            >(&raw mut (*this).wrapper_map.base.base),
        ) && {
            let object_2 =
                &raw const (*RawHashSetIteratorHeapObjectHeaderWrapperInfo::arrow(&raw const it)).second.v8_object.base;
            let a = object.base.base;
            (*object_2).eq(a)
        } {
            // The C++ object is already merged into a wrapper node. Avoid adding a
            // bogus self-edge on the wrapper node.
            return;
        }
        let cpp_entry = Self::get_or_create_node(this, header);
        let v8_entry = HeapSnapshotGenerator::find_entry((*this).generator, object.base.base.ptr() as *mut rt::c_void);
        if v8_entry.is_null() {
            return;
        }
        HeapEntry::set_named_reference(
            v8_entry,
            HeapGraphEdgeType::Internal,
            c"cppgc_object".as_ptr(),
            cpp_entry,
            (*this).generator,
            ReferenceVerification::OffHeapPointer,
        );
    }
}

/// Visitor adds edges from native stack roots to objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingStackVisitor {
    pub base_conservative_tracing_visitor: ConservativeTracingVisitor,
    pub base_stack_visitor: StackVisitor,
    pub base_visitor: Visitor,
    pub graph_builder: *mut CppGraphBuilderImpl,
    pub root_visitor: *mut GraphBuildingRootVisitor,
    pub traced_handles_parent_scope: *const ParentScope,
    pub isolate: *mut Isolate,
    pub traced_handles_scanner: ConservativeTracedHandlesNodeScanner,
}

impl GraphBuildingStackVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 1);
        (*this).base_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 2);
        ConservativeTracedHandlesNodeScanner::destroy(&raw mut (*this).traced_handles_scanner);
        Visitor::destroy(&raw mut (*this).base_visitor);
        StackVisitor::destroy(rt::base_after::<ConservativeTracingVisitor, _, _>(this));
        ConservativeTracingVisitor::destroy(this as *mut ConservativeTracingVisitor);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        graph_builder: *mut CppGraphBuilderImpl,
        heap: *mut CppHeap,
        root_visitor: *mut GraphBuildingRootVisitor,
        traced_handles_parent_scope: *const ParentScope,
    ) {
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 1);
        (*this).base_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 2);
        ConservativeTracingVisitor::construct(
            this as *mut ConservativeTracingVisitor,
            heap as *mut HeapBase,
            HeapBase::page_backend_mut(heap as *mut HeapBase),
            &raw mut (*this).base_visitor,
        );
        *rt::base_after::<ConservativeTracingVisitor, _, StackVisitor>(this) = StackVisitor::new();
        (*this).base_visitor = Visitor::new(VisitorFactory::create_key());
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 1);
        (*this).base_visitor.vptr = rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 2);
        (*this).graph_builder = graph_builder;
        (*this).root_visitor = root_visitor;
        (*this).traced_handles_parent_scope = traced_handles_parent_scope;
        (*this).isolate = CppHeap::isolate(heap);
        ConservativeTracedHandlesNodeScanner::construct(&raw mut (*this).traced_handles_scanner, (*this).isolate);
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, address: *const rt::c_void) {
        // Entry point for stack walk. The conservative visitor dispatches as
        // follows:
        // - Fully constructed objects: visit_fully_constructed_conservatively()
        // - Objects in construction: visit_in_construction_conservatively()
        ConservativeTracingVisitor::trace_conservatively_if_needed(this as *mut ConservativeTracingVisitor, address);
        let node =
            ConservativeTracedHandlesNodeScanner::try_find_node(&raw const (*this).traced_handles_scanner, address);
        if !node.is_null() {
            let object = TracedNode::object(node);
            if is_heap_object(object) {
                CppGraphBuilderImpl::record_traced_reference_on_stack(
                    (*this).graph_builder,
                    (*(*this).traced_handles_parent_scope).entry(),
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_fully_constructed_conservatively(this: *mut Self, header: *mut HeapObjectHeader) {
        Self::visit_conservatively(this, header);
    }

    #[inline]
    pub unsafe fn visit_in_construction_conservatively(
        this: *mut Self,
        header: *mut HeapObjectHeader,
        p2: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        Self::visit_conservatively(this, header);
    }

    #[inline]
    pub unsafe fn visit_conservatively(this: *mut Self, header: *const HeapObjectHeader) {
        GraphBuildingRootVisitor::visit_root(
            (*this).root_visitor,
            HeapObjectHeader::object_start(header) as *const rt::c_void,
            TraceDescriptor {
                base_object_payload: HeapObjectHeader::object_start(header) as *const rt::c_void,
                callback: None,
            },
            SourceLocation::new(),
        );
        CppGraphBuilderImpl::record_object_reachable_from_stack((*this).graph_builder, header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingStackVisitorVtable {
    pub destroy: unsafe fn(*mut GraphBuildingStackVisitor),
    pub delete: unsafe fn(*mut GraphBuildingStackVisitor),
    pub trace_conservatively_if_needed: unsafe fn(*mut GraphBuildingStackVisitor, *const rt::c_void),
    pub visit_fully_constructed_conservatively: unsafe fn(*mut GraphBuildingStackVisitor, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut GraphBuildingStackVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub visit_pointer: unsafe fn(*mut GraphBuildingStackVisitor, *const rt::c_void),
}

impl rt::Destroy for GraphBuildingStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuildingStackVisitor) { GraphBuildingStackVisitor::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static GRAPH_BUILDING_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<GraphBuildingStackVisitorVtable>,
    rt::VTable<StackVisitorVtable>,
    rt::VTable<VisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphBuildingStackVisitorVtable {
            destroy: GraphBuildingStackVisitor::destroy,
            delete: |p0| unsafe {
                GraphBuildingStackVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                ConservativeTracingVisitor::trace_conservatively_if_needed(p0 as *mut ConservativeTracingVisitor, p1)
            },
            visit_fully_constructed_conservatively: GraphBuildingStackVisitor::visit_fully_constructed_conservatively,
            visit_in_construction_conservatively: GraphBuildingStackVisitor::visit_in_construction_conservatively,
            visit_pointer: GraphBuildingStackVisitor::visit_pointer,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_stack_visitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                GraphBuildingStackVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                        as *mut GraphBuildingStackVisitor,
                )
            },
            delete: |p0| unsafe {
                GraphBuildingStackVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                        as *mut GraphBuildingStackVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor)) as *mut rt::c_void
                );
            },
            visit_pointer: |p0, p1| unsafe {
                GraphBuildingStackVisitor::visit_pointer(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                        as *mut GraphBuildingStackVisitor,
                    p1,
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_visitor) as isize),
        type_info: std::ptr::null(),
        slots: VisitorVtable {
            destroy: |p0| unsafe {
                GraphBuildingStackVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
                        as *mut GraphBuildingStackVisitor,
                )
            },
            delete: |p0| unsafe {
                GraphBuildingStackVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
                        as *mut GraphBuildingStackVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_visitor)) as *mut rt::c_void
                );
            },
            register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0, p1, p2) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0) },
            visit: |p0, p1, p2| unsafe { Visitor::visit(p0, p1, p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0, p1, p2, p3, p4) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0, p1, p2, p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::visit_weak_container(p0, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0, p1) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_uncompressed_member(p0, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_compressed_member(p0, p1, p2, p3)
            },
        },
    },
));

impl CppGraphBuilderImpl {
    pub unsafe fn run(this: *mut Self) {
        // Sweeping from a previous GC might still be running, in which case not all
        // pages have been returned to spaces yet.
        Sweeper::finish_if_running(HeapBase::sweeper_mut((*this).cpp_heap as *mut HeapBase));
        rt::object!(
            no_gc = DisallowGarbageCollectionScope::construct(v8_cppgc::CppHeap::get_heap_handle(rt::base_after::<
                HeapBase,
                _,
                _,
            >(
                (*this).cpp_heap
            )))
        );
        // (1) Discover all wrappers and weak containers first. This iterates over all
        // objects in the heap to find all objects traced through trace_weak_container()
        // and TracedReferences with back references.
        let mut pre_pass_iterator = PrePassIterator::new(this, CppHeap::isolate((*this).cpp_heap));
        HeapVisitor::<PrePassIterator>::traverse(
            &raw mut pre_pass_iterator as *mut HeapVisitor<PrePassIterator>,
            HeapBase::raw_heap_mut((*this).cpp_heap as *mut HeapBase),
        );
        // Only once we identified all wrappers we need to merge, we are allowed to
        // create HeapEntries for cppgc objects.
        (*this).pre_pass_done = true;
        // (2a) Visit the stack before iterating the heap. When iterating the heap we
        // need to know for weak containers whether they were reachable from stack or
        // not.
        //
        // Only add stack roots in case the callback is not run from generating a
        // snapshot without stack. This avoids adding false-positive edges when
        // conservatively scanning the stack.
        if Heap::is_gc_with_main_thread_stack(Isolate::heap_mut(CppHeap::isolate((*this).cpp_heap))) {
            let native_stack_root = Self::add_root_node(this, c"C++ native stack roots".as_ptr());
            let native_stack_parent_scope = ParentScope::new(native_stack_root, ParentScopeType::Root);
            let traced_handles_root = Self::add_root_node(this, c"C++ native stack traced handles".as_ptr());
            let traced_handles_parent_scope = ParentScope::new(traced_handles_root, ParentScopeType::Root);
            let mut root_object_visitor = GraphBuildingRootVisitor::new(this, &raw const native_stack_parent_scope);
            rt::object!(
                stack_visitor = GraphBuildingStackVisitor::construct(
                    this,
                    (*this).cpp_heap,
                    &raw mut root_object_visitor,
                    &raw const traced_handles_parent_scope
                )
            );
            Stack::iterate_pointers_until_marker(
                CppHeap::stack((*this).cpp_heap),
                rt::base_after::<ConservativeTracingVisitor, _, _>(stack_visitor),
            );
        }
        // (2b) Add persistent roots.
        let root_node = Self::add_root_node(this, c"C++ Persistent roots".as_ptr());
        let parent_scope = ParentScope::new(root_node, ParentScopeType::Root);
        let mut root_object_visitor = GraphBuildingRootVisitor::new(this, &raw const parent_scope);
        PersistentRegionBase::iterate(
            HeapBase::get_strong_persistent_region((*this).cpp_heap as *mut HeapBase) as *mut PersistentRegionBase,
            &raw mut root_object_visitor.base.base,
        );
        {
            let root_node = Self::add_root_node(this, c"C++ CrossThreadPersistent roots".as_ptr());
            let parent_scope = ParentScope::new(root_node, ParentScopeType::Root);
            let mut root_object_visitor = GraphBuildingRootVisitor::new(this, &raw const parent_scope);
            rt::object!(guard = PersistentRegionLock::construct());
            CrossThreadPersistentRegion::iterate(
                HeapBase::get_strong_cross_thread_persistent_region((*this).cpp_heap as *mut HeapBase),
                &raw mut root_object_visitor.base.base,
            );
        }
        // (3) Iterate over all objects in the heap to create nodes and add edges.
        // Because of (1) and (2) we know which objects are weak containers and/or
        // reachable from stack.
        let mut visitor = LiveObjectsIterator::new(this);
        HeapVisitor::<LiveObjectsIterator>::traverse(
            &raw mut visitor as *mut HeapVisitor<LiveObjectsIterator>,
            HeapBase::raw_heap_mut((*this).cpp_heap as *mut HeapBase),
        );
        // Connect each cppgc wrapper object to its corresponding cpp object.
        let mut begin = RawHashSetJSObject::begin(&raw mut (*this).cpp_heap_wrappers.base);
        let end =
            RawHashSetJSObject::end_mut::<TaggedUnion<UnionCppGCManagedBase>>(&raw mut (*this).cpp_heap_wrappers.base);
        while ne_4::<
            FlatHashSetPolicy<TaggedUnion<UnionCppGCManagedBase>>,
            ObjectHasher,
            KeyEqualSafe,
            TaggedUnion<UnionCppGCManagedBase>,
        >(&raw const begin, &raw const end)
        {
            let object = *RawHashSetIteratorJSObject::deref(&raw const begin);
            Self::add_edge_for_cpp_heap_wrapper(this, object);
            RawHashSetIteratorJSObject::inc(&raw mut begin);
        }
    }
}

impl CppGraphBuilder {
    /// Add the C++ snapshot directly to the heap snapshot. See CppGraphBuilderImpl
    /// for algorithm internals.
    pub unsafe fn run(
        cpp_heap: *mut CppHeap,
        generator: *mut HeapSnapshotGenerator,
        cpp_heap_wrappers: *mut FlatHashSetJSObject,
    ) {
        check_not_null!(generator, c"(generator) != nullptr");
        rt::object!(graph_builder = CppGraphBuilderImpl::construct(cpp_heap, generator, cpp_heap_wrappers));
        CppGraphBuilderImpl::run(graph_builder);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/cpp_snapshot.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
