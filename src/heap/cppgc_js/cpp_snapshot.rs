// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-snapshot.cc, src/heap/cppgc-js/cpp-snapshot.h

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_cppgc;
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::internal::persistent_node::PersistentRegionLock;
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
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::check_not_null;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::traced_handles::ConservativeTracedHandlesNodeScanner;
use crate::src::heap::base::stack::{StackVisitor, StackVisitorVtable};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, RootVisitorBase, VisitorFactory};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::objects::casting::cast;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::heap_object::{HeapObject, is_js_api_wrapper_object, is_js_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntryType, HeapGraphEdgeType, HeapObjectsMap, HeapSnapshot, HeapSnapshotGenerator, IsNativeObject,
    MarkEntryAccessed, ReferenceVerification,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapHeapEntryHeapObjectHeader, FlatHashMapPolicy, FlatHashMapTraceDescriptor, FlatHashMapWrapperInfo,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetHeapObjectHeader, FlatHashSetJSObject, FlatHashSetPolicy,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHeapObjectHeaderHeapEntry, RawHashSetJSObject, eq_const_iterator_2, ne_2, ne_4,
    ne_const_iterator_2, raw_hash_set_2,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub entry: Ptr<HeapEntry>,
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
    // DCHECK_NOT_NULL(entry);
    pub unsafe fn new(entry: Ptr<HeapEntry>, type_: ParentScopeType) -> Self { Self { entry, type_ } }

    #[inline]
    pub unsafe fn entry(self) -> Ptr<HeapEntry> { self.entry }
}

pub unsafe fn extract_embedder_data_backref(
    isolate: Ptr<Isolate>,
    cpp_heap: Ptr<CppHeap>,
    v8_value: Local<Data>,
) -> Ptr<rt::c_void> {
    if !(v8_value.is_value() && v8_value.as_value().is_object()) {
        return Ptr::null();
    }
    let v8_object = Utils::open_direct_handle_data(v8_value.deref());
    if !is_js_object(v8_object.deref_object())
        || !cast::<JSObject, Object, _, Tagged<JSObject>>(v8_object.deref_object()).may_have_embedder_fields()
    {
        return Ptr::null();
    }
    let js_object = cast::<JSObject, Object, _, Tagged<JSObject>>(v8_object.deref_object());
    // Not every object that can have embedder fields is actually a JSApiWrapper.
    if !is_js_api_wrapper_object(js_object.base) {
        return Ptr::null();
    }
    // Wrapper using cpp_heap_wrappable field.
    CppHeapObjectWrapper::from_js_object(js_object)
        .get_cpp_heap_wrappable(IsolateForPointerCompression::new(isolate), ANY_CPP_HEAP_POINTER)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGraphBuilderImpl {
    pub cpp_heap: Ptr<CppHeap>,
    pub generator: Ptr<HeapSnapshotGenerator>,
    pub snapshot: Ptr<HeapSnapshot>,
    pub names: Ptr<StringsStorage>,
    pub heap_object_map: Ptr<HeapObjectsMap>,
    pub nodes: FlatHashMapHeapEntryHeapObjectHeader,
    pub weak_containers: FlatHashMapTraceDescriptor,
    pub objects_reachable_from_stack: FlatHashSetHeapObjectHeader,
    pub cpp_heap_wrappers: FlatHashSetJSObject,
    pub wrapper_map: FlatHashMapWrapperInfo,
    pub pre_pass_done: bool,
}

impl CppGraphBuilderImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.wrapper_map.destroy::<32>();
        self.cpp_heap_wrappers.destroy();
        self.objects_reachable_from_stack.destroy();
        self.weak_containers.destroy::<24>();
        self.nodes.destroy::<16>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperInfo {
    pub entry: Ptr<HeapEntry>,
    pub v8_object: TaggedHeapObject,
    pub detachedness: NodeDetachedness,
}

impl CppGraphBuilderImpl {
    #[inline]
    pub unsafe fn record_wrapper(&self, mut header: Ptr<HeapObjectHeader>, mut info: WrapperInfo) {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>::emplace_heap_object_header(
            &self.wrapper_map,
            header.p(),
            info.p(),
        );
    }

    #[inline]
    pub unsafe fn get_weak_container_trace_descriptor(&self, header: Ptr<HeapObjectHeader>) -> Ptr<TraceDescriptor> {
        let it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>>::find::<
            Ptr<HeapObjectHeader>,
            map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>,
            HashEqHash<Ptr<HeapObjectHeader>>,
        >(&self.weak_containers, Ptr::to(&mut { header }));
        if eq_const_iterator_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>>::end::<
                map_slot_type<Ptr<HeapObjectHeader>, TraceDescriptor>,
            >(&self.weak_containers)),
        ) {
            Ptr::null()
        } else {
            it.arrow().second.p()
        }
    }

    #[inline]
    pub unsafe fn is_reachable_from_stack(&self, header: Ptr<HeapObjectHeader>) -> bool {
        ne_const_iterator_2(
            Ptr::to(&mut raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::find::<
                Ptr<HeapObjectHeader>,
                Ptr<HeapObjectHeader>,
                HashEqHash<Ptr<HeapObjectHeader>>,
            >(&self.objects_reachable_from_stack, Ptr::to(&mut { header }))),
            Ptr::to(&mut raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::end::<Ptr<HeapObjectHeader>>(
                &self.objects_reachable_from_stack,
            )),
        )
    }

    #[inline]
    pub unsafe fn add_root_node(&self, name: Ptr<i8>) -> Ptr<HeapEntry> {
        let id = self.heap_object_map.get_next_id();
        let entry = self.snapshot.add_entry(HeapEntryType::Synthetic, self.names.get_copy(name), id, 0, 0);
        self.snapshot.gc_roots().set_indexed_auto_index_reference(
            HeapGraphEdgeType::Element,
            entry,
            self.generator,
            ReferenceVerification::OffHeapPointer,
        );
        entry
    }

    #[inline]
    pub unsafe fn add_node(&self, header: Ptr<HeapObjectHeader>) -> Ptr<HeapEntry> {
        rt::dcheck!(self.pre_pass_done);
        let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        let lookup_address = header.raw() as usize;
        let id = self.heap_object_map.find_or_add_entry(lookup_address, 0, MarkEntryAccessed::Yes, IsNativeObject::Yes);
        let mut name = header.get_name().value;
        if strcmp(name.raw(), c"Window".as_ptr()) == 0 {
            name = c"Window (cppgc)".p();
        }
        self.snapshot.add_entry(HeapEntryType::Native, self.names.get_copy(name), id, size, 0)
    }

    #[inline]
    pub unsafe fn get_or_create_node(&self, header: Ptr<HeapObjectHeader>) -> Ptr<HeapEntry> {
        rt::dcheck!(self.pre_pass_done);
        let it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>::find_mut::<
            Ptr<HeapObjectHeader>,
            map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>,
            HashEqHash<Ptr<HeapObjectHeader>>,
        >(&self.nodes, Ptr::to(&mut { header }));
        if ne_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>::end_mut::<
                map_slot_type<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>,
            >(&self.nodes)),
        ) {
            return it.arrow().second;
        }
        let w_it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>::find_mut::<
            Ptr<HeapObjectHeader>,
            map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>,
            HashEqHash<Ptr<HeapObjectHeader>>,
        >(&self.wrapper_map, Ptr::to(&mut { header }));
        let entry: Ptr<HeapEntry>;
        if ne_2(
            w_it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>::end_mut::<
                map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>,
            >(&self.wrapper_map)),
        ) {
            entry = w_it.arrow().second.entry;
            let cpp_name = self.names.get_copy(header.get_name().value);
            entry.set_name(HeapSnapshotGenerator::merge_names(self.names, cpp_name, entry.name()));
            entry.set_type(HeapEntryType::Native);
            entry.add_self_size(header.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
            entry.set_detachedness(w_it.arrow().second.detachedness);
            self.heap_object_map.add_merged_native_entry(header.cast(), w_it.arrow().second.v8_object.address());
        } else {
            entry = self.add_node(header);
        }
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<HeapObjectHeader>, Ptr<HeapEntry>>>>::index::<
            Ptr<HeapObjectHeader>,
            Ptr<HeapEntry>,
            Ptr<HeapObjectHeader>,
            RawHashSetIteratorHeapObjectHeaderHeapEntry,
            Ptr<HeapObjectHeader>,
        >(&self.nodes, Ptr::to(&mut { header }))
        .m() = entry;
        entry
    }

    #[inline]
    pub unsafe fn add_edge(&self, parent: Ptr<ParentScope>, header: Ptr<HeapObjectHeader>, edge_name: string_view) {
        let child_entry = self.get_or_create_node(header);
        if !edge_name.empty() {
            parent.entry().set_named_reference(
                HeapGraphEdgeType::Internal,
                self.names
                    .get_copy(rt::scoped(string::with_string_view(edge_name, rt::zeroed!(allocator<i8>))).0.c_str()),
                child_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            parent.entry().set_indexed_auto_index_reference(
                HeapGraphEdgeType::Element,
                child_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn add_weak_edge(
        &self,
        parent: Ptr<ParentScope>,
        header: Ptr<HeapObjectHeader>,
        edge_name: string_view,
    ) {
        let child_entry = self.get_or_create_node(header);
        if !edge_name.empty() {
            parent.entry().set_named_reference(
                HeapGraphEdgeType::Weak,
                self.names
                    .get_copy(rt::scoped(string::with_string_view(edge_name, rt::zeroed!(allocator<i8>))).0.c_str()),
                child_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            // Unlike Element the edge type Weak requires a name, so we use
            // set_named_auto_index_reference here to create a name for the index.
            parent.entry().set_named_auto_index_reference(
                HeapGraphEdgeType::Weak,
                Ptr::null(),
                child_entry,
                self.names,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn add_ephemeron_edge(
        &self,
        table_scope: ParentScope,
        key_scope: ParentScope,
        value_header: Ptr<HeapObjectHeader>,
    ) {
        let key = key_scope.entry();
        let table = table_scope.entry();
        let value = self.get_or_create_node(value_header);
        self.generator.create_ephemeron_edges(table, key, value);
    }

    #[inline]
    pub unsafe fn add_edge_traced_reference_base(
        &self,
        parent: Ptr<ParentScope>,
        ref_: Ptr<TracedReferenceBase>,
        edge_name: string_view,
    ) {
        let v8_data = ref_.get(self.cpp_heap.isolate().cast());
        if v8_data.base.is_empty() {
            return;
        }
        let object = Utils::open_direct_handle_data(v8_data.deref());
        if object.is_null() || is_smi_object(object.deref_object()) {
            return;
        }
        let v8_entry = self.generator.find_entry(Ptr::new(object.deref_object().ptr() as *mut rt::c_void));
        if v8_entry.is_null() {
            return;
        }
        if !edge_name.empty() {
            parent.entry().set_named_reference(
                HeapGraphEdgeType::Internal,
                self.names
                    .get_copy(rt::scoped(string::with_string_view(edge_name, rt::zeroed!(allocator<i8>))).0.c_str()),
                v8_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            parent.entry().set_indexed_auto_index_reference(
                HeapGraphEdgeType::Element,
                v8_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn add_root_edge(
        &self,
        root: Ptr<HeapEntry>,
        child_header: Ptr<HeapObjectHeader>,
        edge_name: Ptr<string>,
    ) {
        let child_entry = self.get_or_create_node(child_header);
        if !edge_name.empty() {
            root.set_named_reference(
                HeapGraphEdgeType::Internal,
                self.names.get_copy(edge_name.c_str()),
                child_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        } else {
            root.set_indexed_auto_index_reference(
                HeapGraphEdgeType::Element,
                child_entry,
                self.generator,
                ReferenceVerification::OffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn cpp_heap(&self) -> Ptr<CppHeap> { self.cpp_heap }

    #[inline]
    pub unsafe fn generator(&self) -> Ptr<HeapSnapshotGenerator> { self.generator }
}

impl rt::Destroy for CppGraphBuilderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGraphBuilderImpl) { CppGraphBuilderImpl::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingVisitor {
    pub base: JSVisitor,
    pub graph_builder: Ptr<CppGraphBuilderImpl>,
    pub parent_scope: Ptr<ParentScope>,
    pub edge_name: string,
}

rt::derives!(GraphBuildingVisitor, base: JSVisitor);

impl GraphBuildingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.edge_name.destroy();
        JSVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn new(graph_builder: Ptr<CppGraphBuilderImpl>, parent_scope: Ptr<ParentScope>) -> Self {
        let mut this = Self {
            base: JSVisitor::new(VisitorFactory::create_key()),
            graph_builder,
            parent_scope,
            edge_name: string::new(),
        };
        this.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_VISITOR_VTABLE));
        this
    }

    /// C++ handling.
    #[inline]
    pub unsafe fn visit_void(&self, p1: Ptr<rt::c_void>, desc: TraceDescriptor) {
        self.graph_builder.add_edge(
            self.parent_scope,
            HeapObjectHeader::from_object(desc.base_object_payload),
            self.edge_name.to_basic_string_view(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak(
        &self,
        p1: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: Ptr<rt::c_void>,
    ) {
        self.graph_builder.add_weak_edge(
            self.parent_scope,
            HeapObjectHeader::from_object(desc.base_object_payload),
            self.edge_name.to_basic_string_view(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        p1: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        p3: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: Ptr<rt::c_void>,
    ) {
        let container_header = HeapObjectHeader::from_object(strong_desc.base_object_payload);
        // Add an edge from the object holding the weak container to the weak
        // container itself.
        self.graph_builder.add_edge(self.parent_scope, container_header, self.edge_name.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn visit_ephemeron(&self, key: Ptr<rt::c_void>, value: Ptr<rt::c_void>, value_desc: TraceDescriptor) {
        let key_header = HeapObjectHeader::from_object(key);
        let key_entry = self.graph_builder.get_or_create_node(key_header);
        let key_scope = ParentScope::new(key_entry, ParentScopeType::Regular);
        if value_desc.base_object_payload.is_null() {
            // Value does not represent an actual GarbageCollected object but rather
            // should be traced eagerly.
            rt::scoped!(Self, key_visitor = Self::new(self.graph_builder, key_scope.p()));
            key_visitor.set_edge_name(*EPHEMERON_EDGE_NAME.p());
            rt::known(value_desc.callback)(key_visitor.base.base.p().raw(), value.raw());
            return;
        }
        // Regular path where both key and value are GarbageCollected objects.
        let value_header = HeapObjectHeader::from_object(value);
        self.graph_builder.add_ephemeron_edge(*self.parent_scope, key_scope, value_header);
    }

    /// JS handling.
    #[inline]
    pub unsafe fn visit(&self, ref_: Ptr<TracedReferenceBase>) {
        self.graph_builder.add_edge_traced_reference_base(
            self.parent_scope,
            ref_,
            self.edge_name.to_basic_string_view(),
        );
    }

    #[inline]
    pub unsafe fn set_edge_name(&self, edge_name: string_view) { self.edge_name.assign_2(edge_name); }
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
    pub handle_movable_reference: unsafe fn(*mut GraphBuildingVisitor, *mut Ptr<rt::c_void>),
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
    unsafe fn destroy(this: *mut GraphBuildingVisitor) { GraphBuildingVisitor::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static GRAPH_BUILDING_VISITOR_VTABLE: rt::Const<(rt::VTable<GraphBuildingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphBuildingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { (*p0).visit_void(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
            visit_2: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassVisitor {
    pub base: JSVisitor,
    pub graph_builder: Ptr<CppGraphBuilderImpl>,
    pub isolate: Ptr<Isolate>,
    pub current_header: Ptr<HeapObjectHeader>,
}

rt::derives!(PrePassVisitor, base: JSVisitor);

impl PrePassVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { JSVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(graph_builder: Ptr<CppGraphBuilderImpl>, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            base: JSVisitor::new(VisitorFactory::create_key()),
            graph_builder,
            isolate,
            current_header: Ptr::null(),
        };
        this.vptr = Ptr::new(rt::table!(PRE_PASS_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn set_current_header(&self, header: Ptr<HeapObjectHeader>) { self.m().current_header = header; }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        p1: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: Ptr<rt::c_void>,
    ) {
        if strong_desc.base_object_payload.is_null() {
            return;
        }
        self.graph_builder
            .record_weak_container(HeapObjectHeader::from_object(strong_desc.base_object_payload), weak_desc);
    }

    #[inline]
    pub unsafe fn visit(&self, ref_: Ptr<TracedReferenceBase>) {
        rt::dcheck!(!self.current_header.is_null());
        let v8_data = ref_.get(self.isolate.cast());
        if v8_data.base.is_empty() {
            return;
        }
        let back_ref = extract_embedder_data_backref(self.isolate, self.graph_builder.cpp_heap(), v8_data);
        if back_ref.is_null() {
            return;
        }
        let back_header = HeapObjectHeader::from_object_mut(back_ref);
        if back_header != self.current_header {
            return;
        }
        let object = Utils::open_direct_handle_data(v8_data.deref());
        if object.is_null() || is_smi_object(object.deref_object()) {
            return;
        }
        let v8_entry =
            self.graph_builder.generator().find_entry(Ptr::new(object.deref_object().ptr() as *mut rt::c_void));
        if v8_entry.is_null() {
            return;
        }
        let mut detachedness = NodeDetachedness::Unknown;
        let profiler = self.isolate.heap_mut().heap_profiler();
        if profiler.has_get_detachedness_callback() && v8_data.is_value() {
            detachedness = profiler.get_detachedness(v8_data.as_value(), 0);
        }
        self.graph_builder.record_wrapper(
            self.current_header,
            WrapperInfo {
                entry: v8_entry,
                v8_object: cast::<HeapObject, Object, _, _>(object.deref_object()),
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
    pub handle_movable_reference: unsafe fn(*mut PrePassVisitor, *mut Ptr<rt::c_void>),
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
    type_info: ptr::null(),
    slots: PrePassVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
        visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
        },
        handle_movable_reference: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
        visit_2: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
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
    pub unsafe fn new(graph_builder: Ptr<CppGraphBuilderImpl>, isolate: Ptr<Isolate>) -> Self {
        Self { visitor: PrePassVisitor::new(graph_builder, isolate) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        if header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        self.visitor.set_current_header(header);
        header.trace_impl::<{ AccessMode::NonAtomic as u8 }>(self.visitor.base.base.p());
        self.visitor.set_current_header(Ptr::null());
        true
    }
}

rt::derives!(PrePassIterator as HeapVisitor<PrePassIterator>);

/// Iterating live objects to create nodes and add edges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectsIterator {
    pub graph_builder: Ptr<CppGraphBuilderImpl>,
}

impl LiveObjectsIterator {
    #[inline]
    pub unsafe fn new(graph_builder: Ptr<CppGraphBuilderImpl>) -> Self { Self { graph_builder } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        if header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            // TODO(mlippautz): Handle in-construction objects.
            return true;
        }
        let entry = self.graph_builder.get_or_create_node(header);
        let parent_scope = ParentScope::new(entry, ParentScopeType::Regular);
        rt::scoped!(
            GraphBuildingVisitor,
            object_visitor = GraphBuildingVisitor::new(self.graph_builder, parent_scope.p())
        );
        let weak_desc = self.graph_builder.get_weak_container_trace_descriptor(header);
        if !weak_desc.is_null() && !self.graph_builder.is_reachable_from_stack(header) {
            // For WeakContainers we call the weak tracing method if available.
            // WeakContainer do not need to have a callback, see
            // process_weak_container() in cppgc/marking-state.h.
            if weak_desc.callback.is_some() {
                rt::known(weak_desc.callback)(object_visitor.base.base.p().raw(), weak_desc.base_object_payload.raw());
            }
        } else {
            // For all other cases we call the regular Trace() method on that object.
            // This is the default case.
            header.trace_impl::<{ AccessMode::NonAtomic as u8 }>(object_visitor.base.base.p());
        }
        true
    }
}

rt::derives!(LiveObjectsIterator as HeapVisitor<LiveObjectsIterator>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingRootVisitor {
    pub base: RootVisitorBase,
    pub graph_builder: Ptr<CppGraphBuilderImpl>,
    pub parent_scope: Ptr<ParentScope>,
}

rt::derives!(GraphBuildingRootVisitor, base: RootVisitorBase);

impl GraphBuildingRootVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn new(graph_builder: Ptr<CppGraphBuilderImpl>, parent_scope: Ptr<ParentScope>) -> Self {
        let mut this = Self { base: RootVisitorBase::new(), graph_builder, parent_scope };
        this.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_ROOT_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root(&self, p1: Ptr<rt::c_void>, desc: TraceDescriptor, loc: SourceLocation) {
        self.graph_builder.add_root_edge_source_location(
            self.parent_scope.entry(),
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
        type_info: ptr::null(),
        slots: GraphBuildingRootVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root: |p0, p1, p2, p3| unsafe { (*p0).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3)) },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_weak_root(Ptr::new(p1), p2, p3, Ptr::new(p4), rt::same_bytes(p5))
            },
        },
    },));

impl CppGraphBuilderImpl {
    pub unsafe fn construct(
        &self,
        cpp_heap: Ptr<CppHeap>,
        generator: Ptr<HeapSnapshotGenerator>,
        cpp_heap_wrappers: Ptr<FlatHashSetJSObject>,
    ) {
        self.m().cpp_heap = cpp_heap;
        self.m().generator = generator;
        self.m().snapshot = generator.snapshot();
        self.m().names = self.snapshot.profiler().names();
        self.m().heap_object_map = self.snapshot.profiler().heap_object_map();
        self.m().nodes = FlatHashMapHeapEntryHeapObjectHeader::new();
        self.m().weak_containers = FlatHashMapTraceDescriptor::new();
        self.m().objects_reachable_from_stack = FlatHashSetHeapObjectHeader::new();
        self.m().cpp_heap_wrappers = FlatHashSetJSObject::new_move::<false, (), (), (), false>(cpp_heap_wrappers);
        self.m().wrapper_map = FlatHashMapWrapperInfo::new();
        self.m().pre_pass_done = false;
    }

    pub unsafe fn record_object_reachable_from_stack(&self, header: Ptr<HeapObjectHeader>) {
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::insert::<
            Ptr<HeapObjectHeader>,
            Ptr<HeapObjectHeader>,
            (),
        >(&self.objects_reachable_from_stack, header);
    }

    pub unsafe fn record_weak_container(&self, header: Ptr<HeapObjectHeader>, mut weak_desc: TraceDescriptor) {
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, TraceDescriptor>>::emplace::<
            Ptr<HeapObjectHeader>,
            Ptr<TraceDescriptor>,
            TraceDescriptor,
            HashEqHash<Ptr<HeapObjectHeader>>,
        >(&self.weak_containers, Ptr::to(&mut { header }), weak_desc.p());
    }

    pub unsafe fn add_root_edge_source_location(
        &self,
        root: Ptr<HeapEntry>,
        header: Ptr<HeapObjectHeader>,
        loc: SourceLocation,
    ) {
        rt::object!(string, t = loc.to_string());
        self.add_root_edge(root, header, t);
    }

    pub unsafe fn record_traced_reference_on_stack(&self, root: Ptr<HeapEntry>, object: TaggedHeapObject) {
        let v8_entry = self.generator.find_entry(Ptr::new(object.base.ptr() as *mut rt::c_void));
        if v8_entry.is_null() {
            return;
        }
        root.set_indexed_auto_index_reference(
            HeapGraphEdgeType::Element,
            v8_entry,
            self.generator,
            ReferenceVerification::OffHeapPointer,
        );
    }

    pub unsafe fn add_edge_for_cpp_heap_wrapper(&self, object: TaggedUnion<UnionCppGCManagedBase>) {
        let cpp_object = CppHeapObjectWrapper::from(object)
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(self.cpp_heap.isolate()), ANY_CPP_HEAP_POINTER);
        if cpp_object.is_null() {
            return;
        }
        let header = HeapObjectHeader::from_object_mut(cpp_object);
        let it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>::find_mut::<
            Ptr<HeapObjectHeader>,
            map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>,
            HashEqHash<Ptr<HeapObjectHeader>>,
        >(&self.wrapper_map, Ptr::to(&mut { header }));
        if ne_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<HeapObjectHeader>, WrapperInfo>>::end_mut::<
                map_slot_type<Ptr<HeapObjectHeader>, WrapperInfo>,
            >(&self.wrapper_map)),
        ) && {
            let object_2 = it.arrow().second.v8_object.base.p();
            let a = object.base.base;
            (*object_2).eq(a)
        } {
            // The C++ object is already merged into a wrapper node. Avoid adding a
            // bogus self-edge on the wrapper node.
            return;
        }
        let cpp_entry = self.get_or_create_node(header);
        let v8_entry = self.generator.find_entry(Ptr::new(object.base.base.ptr() as *mut rt::c_void));
        if v8_entry.is_null() {
            return;
        }
        v8_entry.set_named_reference(
            HeapGraphEdgeType::Internal,
            c"cppgc_object".p(),
            cpp_entry,
            self.generator,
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
    pub graph_builder: Ptr<CppGraphBuilderImpl>,
    pub root_visitor: Ptr<GraphBuildingRootVisitor>,
    pub traced_handles_parent_scope: Ptr<ParentScope>,
    pub isolate: Ptr<Isolate>,
    pub traced_handles_scanner: ConservativeTracedHandlesNodeScanner,
}

rt::derives!(GraphBuildingStackVisitor, base_conservative_tracing_visitor: ConservativeTracingVisitor);

impl GraphBuildingStackVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 1));
        self.m().base_visitor.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 2));
        self.traced_handles_scanner.destroy();
        self.base_visitor.destroy();
        rt::base_after!(self.p(), ConservativeTracingVisitor, StackVisitor).destroy();
        ConservativeTracingVisitor::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        graph_builder: Ptr<CppGraphBuilderImpl>,
        heap: Ptr<CppHeap>,
        root_visitor: Ptr<GraphBuildingRootVisitor>,
        traced_handles_parent_scope: Ptr<ParentScope>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 1));
        self.m().base_visitor.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 2));
        ConservativeTracingVisitor::construct(self, heap.cast(), heap.page_backend_mut(), self.base_visitor.p());
        *rt::base_after!(self.p(), ConservativeTracingVisitor, StackVisitor).m() = StackVisitor::new();
        self.m().base_visitor = Visitor::new(VisitorFactory::create_key());
        self.m().vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 1));
        self.m().base_visitor.vptr = Ptr::new(rt::table!(GRAPH_BUILDING_STACK_VISITOR_VTABLE, 2));
        self.m().graph_builder = graph_builder;
        self.m().root_visitor = root_visitor;
        self.m().traced_handles_parent_scope = traced_handles_parent_scope;
        self.m().isolate = heap.isolate();
        self.traced_handles_scanner.construct(self.isolate);
    }

    #[inline]
    pub unsafe fn visit_pointer(&self, address: Ptr<rt::c_void>) {
        // Entry point for stack walk. The conservative visitor dispatches as
        // follows:
        // - Fully constructed objects: visit_fully_constructed_conservatively()
        // - Objects in construction: visit_in_construction_conservatively()
        self.trace_conservatively_if_needed(address);
        let node = self.traced_handles_scanner.try_find_node(address);
        if !node.is_null() {
            let object = node.object();
            if is_heap_object(object) {
                self.graph_builder.record_traced_reference_on_stack(
                    self.traced_handles_parent_scope.entry(),
                    cast::<HeapObject, Object, _, _>(object),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_fully_constructed_conservatively(&self, header: Ptr<HeapObjectHeader>) {
        self.visit_conservatively(header);
    }

    #[inline]
    pub unsafe fn visit_in_construction_conservatively(
        &self,
        header: Ptr<HeapObjectHeader>,
        p2: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        self.visit_conservatively(header);
    }

    #[inline]
    pub unsafe fn visit_conservatively(&self, header: Ptr<HeapObjectHeader>) {
        self.root_visitor.visit_root(
            header.object_start().cast(),
            TraceDescriptor { base_object_payload: header.object_start().cast(), callback: None },
            SourceLocation::new(),
        );
        self.graph_builder.record_object_reachable_from_stack(header);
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
    unsafe fn destroy(this: *mut GraphBuildingStackVisitor) { GraphBuildingStackVisitor::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static GRAPH_BUILDING_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<GraphBuildingStackVisitorVtable>,
    rt::VTable<StackVisitorVtable>,
    rt::VTable<VisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphBuildingStackVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeTracingVisitor).trace_conservatively_if_needed(Ptr::new(p1))
            },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                (*p0).visit_fully_constructed_conservatively(Ptr::new(p1))
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                (*p0).visit_in_construction_conservatively(Ptr::new(p1), p2)
            },
            visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .visit_pointer(Ptr::new(p1))
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_visitor) as isize),
        type_info: ptr::null(),
        slots: VisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            register_weak_callback: |p0, p1, p2| unsafe { (*p0).register_weak_callback(p1, Ptr::new(p2)) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { (*p0).is_concurrent() },
            visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe { (*p0).handle_movable_reference(Ptr::new(p1)) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },
));

impl CppGraphBuilderImpl {
    pub unsafe fn run(&self) {
        // Sweeping from a previous GC might still be running, in which case not all
        // pages have been returned to spaces yet.
        self.cpp_heap.sweeper_mut().finish_if_running();
        rt::object!(
            no_gc = DisallowGarbageCollectionScope::construct(
                rt::base_after!(self.cpp_heap, HeapBase, v8_cppgc::CppHeap).get_heap_handle()
            )
        );
        // (1) Discover all wrappers and weak containers first. This iterates over all
        // objects in the heap to find all objects traced through trace_weak_container()
        // and TracedReferences with back references.
        let mut pre_pass_iterator = PrePassIterator::new(self.p(), self.cpp_heap.isolate());
        pre_pass_iterator.traverse_raw_heap(self.cpp_heap.raw_heap_mut());
        // Only once we identified all wrappers we need to merge, we are allowed to
        // create HeapEntries for cppgc objects.
        self.m().pre_pass_done = true;
        // (2a) Visit the stack before iterating the heap. When iterating the heap we
        // need to know for weak containers whether they were reachable from stack or
        // not.
        //
        // Only add stack roots in case the callback is not run from generating a
        // snapshot without stack. This avoids adding false-positive edges when
        // conservatively scanning the stack.
        if self.cpp_heap.isolate().heap_mut().is_gc_with_main_thread_stack() {
            let native_stack_root = self.add_root_node(c"C++ native stack roots".p());
            let native_stack_parent_scope = ParentScope::new(native_stack_root, ParentScopeType::Root);
            let traced_handles_root = self.add_root_node(c"C++ native stack traced handles".p());
            let traced_handles_parent_scope = ParentScope::new(traced_handles_root, ParentScopeType::Root);
            let mut root_object_visitor = GraphBuildingRootVisitor::new(self.p(), native_stack_parent_scope.p());
            rt::object!(
                stack_visitor = GraphBuildingStackVisitor::construct(
                    self.p(),
                    self.cpp_heap,
                    root_object_visitor.p(),
                    traced_handles_parent_scope.p()
                )
            );
            self.cpp_heap.stack().iterate_pointers_until_marker(
                stack_visitor.cast::<u8>().add(size_of::<ConservativeTracingVisitor>()).cast(),
            );
        }
        // (2b) Add persistent roots.
        let root_node = self.add_root_node(c"C++ Persistent roots".p());
        let parent_scope = ParentScope::new(root_node, ParentScopeType::Root);
        let mut root_object_visitor = GraphBuildingRootVisitor::new(self.p(), parent_scope.p());
        self.cpp_heap.get_strong_persistent_region().iterate(root_object_visitor.base.base.p());
        {
            let root_node = self.add_root_node(c"C++ CrossThreadPersistent roots".p());
            let parent_scope = ParentScope::new(root_node, ParentScopeType::Root);
            let mut root_object_visitor = GraphBuildingRootVisitor::new(self.p(), parent_scope.p());
            rt::object!(guard = PersistentRegionLock::construct());
            self.cpp_heap.get_strong_cross_thread_persistent_region().iterate(root_object_visitor.base.base.p());
        }
        // (3) Iterate over all objects in the heap to create nodes and add edges.
        // Because of (1) and (2) we know which objects are weak containers and/or
        // reachable from stack.
        let mut visitor = LiveObjectsIterator::new(self.p());
        visitor.traverse_raw_heap(self.cpp_heap.raw_heap_mut());
        // Connect each cppgc wrapper object to its corresponding cpp object.
        let begin = RawHashSetJSObject::begin(&self.cpp_heap_wrappers);
        let end = RawHashSetJSObject::end_mut::<TaggedUnion<UnionCppGCManagedBase>>(&self.cpp_heap_wrappers);
        while ne_4(begin.p(), end.p()) {
            let object = *begin.deref::<TaggedUnion<UnionCppGCManagedBase>>();
            self.add_edge_for_cpp_heap_wrapper(object);
            begin.inc();
        }
    }
}

impl CppGraphBuilder {
    /// Add the C++ snapshot directly to the heap snapshot. See CppGraphBuilderImpl
    /// for algorithm internals.
    pub unsafe fn run(
        cpp_heap: Ptr<CppHeap>,
        generator: Ptr<HeapSnapshotGenerator>,
        cpp_heap_wrappers: Ptr<FlatHashSetJSObject>,
    ) {
        check_not_null!(generator, c"(generator) != nullptr");
        rt::object!(graph_builder = CppGraphBuilderImpl::construct(cpp_heap, generator, cpp_heap_wrappers));
        graph_builder.run();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/cpp_snapshot.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
