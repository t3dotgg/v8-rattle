// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-snapshot.cc, src/heap/cppgc-js/cpp-snapshot.h

use crate::imports::strcmp;
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::internal::persistent_node::{
    CrossThreadPersistentRegion, PersistentRegionBase, PersistentRegionLock,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{RootVisitor, Visitor, Visitor_vtable};
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::{EmbedderGraph_Node_Detachedness, embedder_graph_node_detachedness};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::traced_handles::{ConservativeTracedHandlesNodeScanner, TracedNode};
use crate::src::heap::base::stack::{Stack, StackVisitor, StackVisitor_vtable};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, RootVisitorBase, VisitorFactory};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::heap_object::{IsJSApiWrapperObject, IsJSObject};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapGraphEdge, HeapObjectsMap, HeapSnapshot, HeapSnapshotGenerator, heap_objects_map_is_native_object,
    heap_objects_map_mark_entry_accessed,
};
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, flat_hash_map_0d1d, flat_hash_map_9789, flat_hash_map_e2cb,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, flat_hash_set_3723, flat_hash_set_d04b,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_869e;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f01f,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f,
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_op_ne_iterator_ref_iterator_ref_c0f7f,
    container_internal_raw_hash_set_60269, raw_hash_set_3842, raw_hash_set_3842_const_iterator, raw_hash_set_4bd7,
    raw_hash_set_4bd7_iterator, raw_hash_set_9600, raw_hash_set_9600_iterator, raw_hash_set_cc36,
    raw_hash_set_cc36_iterator,
};
use rt::offset_of;

pub static kEphemeronEdgeName: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"part of key -> value pair in ephemeron table".as_ptr(),
        __size_: 44,
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentScope {
    pub entry_: *mut HeapEntry,
    pub type_: ParentScope_Type,
}

pub type ParentScope_Type = i32;
pub mod parent_scope_type {
    pub const kRegular: i32 = 0;
    pub const kRoot: i32 = 1;
}

impl ParentScope {
    #[inline]
    pub unsafe fn new(entry: *mut HeapEntry, type_: ParentScope_Type) -> Self { Self { entry_: entry, type_ } }

    #[inline]
    pub unsafe fn entry(self) -> *mut HeapEntry { self.entry_ }
}

pub unsafe fn ExtractEmbedderDataBackref(
    isolate: *mut Isolate,
    cpp_heap: *mut CppHeap,
    v8_value: Local<Data>,
) -> *mut rt::c_void {
    if !(Data::IsValue(Local::<Data>::op_arrow(&raw const v8_value))
        && Value::IsObject(Local::<Value>::op_arrow(&v8_value.v8_As_const_432_fa655::<Value>())))
    {
        return std::ptr::null_mut::<rt::c_void>();
    }
    let v8_object = Utils::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const v8_value), false);
    if !IsJSObject(v8_object.internal_op_deref_const_1a7e3())
        || !JSObject::MayHaveEmbedderFields(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                v8_object.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    {
        return std::ptr::null_mut::<rt::c_void>();
    }
    let js_object = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
        v8_object.internal_op_deref_const_1a7e3(),
        SourceLocation::CurrentIfDebug(),
    );
    // Not every object that can have embedder fields is actually a JSApiWrapper.
    if !IsJSApiWrapperObject(js_object.base) {
        return std::ptr::null_mut::<rt::c_void>();
    }
    // Wrapper using cpp_heap_wrappable field.
    CppHeapObjectWrapper::new(js_object)
        .GetCppHeapWrappable(IsolateForPointerCompression::new_Isolate(isolate), kAnyCppHeapPointer)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGraphBuilderImpl {
    pub cpp_heap_: *mut CppHeap,
    pub generator_: *mut HeapSnapshotGenerator,
    pub snapshot_: *mut HeapSnapshot,
    pub names_: *mut StringsStorage,
    pub heap_object_map_: *mut HeapObjectsMap,
    pub nodes_: flat_hash_map_e2cb,
    pub weak_containers_: flat_hash_map_0d1d,
    pub objects_reachable_from_stack_: flat_hash_set_d04b,
    pub cpp_heap_wrappers_: flat_hash_set_3723,
    pub wrapper_map_: flat_hash_map_9789,
    pub pre_pass_done_: bool,
}

impl rt::Destroy for CppGraphBuilderImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGraphBuilderImpl) { CppGraphBuilderImpl::dtor(this) }
}

impl CppGraphBuilderImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_map_9789::absl_dtor_342f3(&raw mut (*this).wrapper_map_);
        flat_hash_set_3723::absl_dtor_ee225(&raw mut (*this).cpp_heap_wrappers_);
        flat_hash_set_d04b::absl_dtor_9d6e1(&raw mut (*this).objects_reachable_from_stack_);
        flat_hash_map_0d1d::absl_dtor_7492d(&raw mut (*this).weak_containers_);
        flat_hash_map_e2cb::absl_dtor_7a24f(&raw mut (*this).nodes_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGraphBuilderImpl_WrapperInfo {
    pub entry: *mut HeapEntry,
    pub v8_object: Tagged_HeapObject,
    pub detachedness: EmbedderGraph_Node_Detachedness,
}

impl CppGraphBuilderImpl {
    #[inline]
    pub unsafe fn RecordWrapper(
        this: *mut Self,
        mut header: *const HeapObjectHeader,
        mut info: CppGraphBuilderImpl_WrapperInfo,
    ) {
        raw_hash_set_cc36::emplace_0287(&raw mut (*this).wrapper_map_.base.base, &raw mut header, &raw mut info);
    }

    #[inline]
    pub unsafe fn GetWeakContainerTraceDescriptor(
        this: *const Self,
        header: *const HeapObjectHeader,
    ) -> *const TraceDescriptor {
        let it = raw_hash_set_3842::find_const_HeapObjectHeader_ptr(&raw const (*this).weak_containers_.base.base, &{
            header
        });
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f01f::<
            FlatHashMapPolicy<*const HeapObjectHeader, TraceDescriptor>,
            map_slot_type<*const HeapObjectHeader, TraceDescriptor>,
        >(
            &raw const it,
            &raw_hash_set_3842::end_const::<map_slot_type<*const HeapObjectHeader, TraceDescriptor>>(
                &raw const (*this).weak_containers_.base.base,
            ),
        ) {
            std::ptr::null::<TraceDescriptor>()
        } else {
            &raw const (*raw_hash_set_3842_const_iterator::op_arrow(&raw const it)).second
        }
    }

    #[inline]
    pub unsafe fn IsReachableFromStack(this: *const Self, header: *const HeapObjectHeader) -> bool {
        container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>(&container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const HeapObjectHeader>>::container_internal_find_T_const_3522_c943d(&raw const (*this).objects_reachable_from_stack_.base, &{ header }), &container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const HeapObjectHeader>>::end_const::<*const HeapObjectHeader>(&raw const (*this).objects_reachable_from_stack_.base))
    }

    #[inline]
    pub unsafe fn AddRootNode(this: *mut Self, name: *const i8) -> *mut HeapEntry {
        let id = HeapObjectsMap::get_next_id((*this).heap_object_map_);
        let entry = HeapSnapshot::AddEntry(
            (*this).snapshot_,
            HeapEntry::kSynthetic,
            StringsStorage::GetCopy((*this).names_, name),
            id,
            0,
            0,
        );
        HeapEntry::SetIndexedAutoIndexReference(
            HeapSnapshot::gc_roots((*this).snapshot_),
            HeapGraphEdge::kElement,
            entry,
            (*this).generator_,
            HeapEntry::kOffHeapPointer,
        );
        entry
    }

    #[inline]
    pub unsafe fn AddNode(this: *mut Self, header: *const HeapObjectHeader) -> *mut HeapEntry {
        let size = HeapObjectHeader::AllocatedSize_0(header);
        let lookup_address = header as usize;
        let id = HeapObjectsMap::FindOrAddEntry(
            (*this).heap_object_map_,
            lookup_address,
            0,
            heap_objects_map_mark_entry_accessed::kYes,
            heap_objects_map_is_native_object::kYes,
        );
        let mut name = HeapObjectHeader::GetName(header).value;
        if strcmp(name, c"Window".as_ptr()) == 0 {
            name = c"Window (cppgc)".as_ptr();
        }
        HeapSnapshot::AddEntry(
            (*this).snapshot_,
            HeapEntry::kNative,
            StringsStorage::GetCopy((*this).names_, name),
            id,
            size,
            0,
        )
    }

    #[inline]
    pub unsafe fn GetOrCreateNode(this: *mut Self, header: *const HeapObjectHeader) -> *mut HeapEntry {
        let it =
            raw_hash_set_4bd7::container_internal_find_T_3509_5b999(&raw mut (*this).nodes_.base.base, &{ header });
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>,
            map_slot_type<*const HeapObjectHeader, *mut HeapEntry>,
        >(
            &raw const it,
            &raw_hash_set_4bd7::end::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>(
                &raw mut (*this).nodes_.base.base,
            ),
        ) {
            return (*raw_hash_set_4bd7_iterator::op_arrow(&raw const it)).second;
        }
        let w_it = raw_hash_set_cc36::container_internal_find_T_3509_5b999(&raw mut (*this).wrapper_map_.base.base, &{
            header
        });
        let entry: *mut HeapEntry;
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
            map_slot_type<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
        >(
            &raw const w_it,
            &raw_hash_set_cc36::end::<map_slot_type<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>(
                &raw mut (*this).wrapper_map_.base.base,
            ),
        ) {
            entry = (*raw_hash_set_cc36_iterator::op_arrow(&raw const w_it)).second.entry;
            let cpp_name = StringsStorage::GetCopy((*this).names_, HeapObjectHeader::GetName(header).value);
            HeapEntry::set_name(
                entry,
                HeapSnapshotGenerator::MergeNames((*this).names_, cpp_name, HeapEntry::name(entry)),
            );
            HeapEntry::set_type(entry, HeapEntry::kNative);
            HeapEntry::add_self_size(entry, HeapObjectHeader::AllocatedSize_0(header));
            HeapEntry::set_detachedness(
                entry,
                (*raw_hash_set_cc36_iterator::op_arrow(&raw const w_it)).second.detachedness,
            );
            HeapObjectsMap::AddMergedNativeEntry(
                (*this).heap_object_map_,
                header as *mut rt::c_void,
                (*raw_hash_set_cc36_iterator::op_arrow(&raw const w_it)).second.v8_object.address(),
            );
        } else {
            entry = Self::AddNode(this, header);
        }
        *raw_hash_map_869e::op_index_9e60(&raw mut (*this).nodes_.base, &mut { header }) = entry;
        entry
    }

    #[inline]
    pub unsafe fn AddEdge(
        this: *mut Self,
        parent: *const ParentScope,
        header: *const HeapObjectHeader,
        edge_name: basic_string_view<i8, char_traits_i8>,
    ) {
        let child_entry = Self::GetOrCreateNode(this, header);
        if !edge_name.empty() {
            {
                rt::temp!(t_1, basic_string<i8>);
                HeapEntry::SetNamedReference(
                    (*parent).entry(),
                    HeapGraphEdge::kInternal,
                    StringsStorage::GetCopy(
                        (*this).names_,
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(t_1.p(), edge_name, rt::zeroed!(allocator<i8>));
                            t_1.live()
                        }),
                    ),
                    child_entry,
                    (*this).generator_,
                    HeapEntry::kOffHeapPointer,
                );
            }
        } else {
            HeapEntry::SetIndexedAutoIndexReference(
                (*parent).entry(),
                HeapGraphEdge::kElement,
                child_entry,
                (*this).generator_,
                HeapEntry::kOffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn AddWeakEdge(
        this: *mut Self,
        parent: *const ParentScope,
        header: *const HeapObjectHeader,
        edge_name: basic_string_view<i8, char_traits_i8>,
    ) {
        let child_entry = Self::GetOrCreateNode(this, header);
        if !edge_name.empty() {
            {
                rt::temp!(t_1, basic_string<i8>);
                HeapEntry::SetNamedReference(
                    (*parent).entry(),
                    HeapGraphEdge::kWeak,
                    StringsStorage::GetCopy(
                        (*this).names_,
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(t_1.p(), edge_name, rt::zeroed!(allocator<i8>));
                            t_1.live()
                        }),
                    ),
                    child_entry,
                    (*this).generator_,
                    HeapEntry::kOffHeapPointer,
                );
            }
        } else {
            // Unlike kElement the edge type kWeak requires a name, so we use
            // SetNamedAutoIndexReference here to create a name for the index.
            HeapEntry::SetNamedAutoIndexReference(
                (*parent).entry(),
                HeapGraphEdge::kWeak,
                std::ptr::null::<i8>(),
                child_entry,
                (*this).names_,
                (*this).generator_,
                HeapEntry::kOffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn AddEphemeronEdge(
        this: *mut Self,
        table_scope: ParentScope,
        key_scope: ParentScope,
        value_header: *const HeapObjectHeader,
    ) {
        let key = key_scope.entry();
        let table = table_scope.entry();
        let value = Self::GetOrCreateNode(this, value_header);
        HeapSnapshotGenerator::CreateEphemeronEdges((*this).generator_, table, key, value);
    }

    #[inline]
    pub unsafe fn AddEdge_TracedReferenceBase_ref(
        this: *mut Self,
        parent: *const ParentScope,
        ref_: *const TracedReferenceBase,
        edge_name: basic_string_view<i8, char_traits_i8>,
    ) {
        let v8_data = TracedReferenceBase::Get(
            ref_,
            CppHeap::isolate((*this).cpp_heap_) as *mut crate::include::v8_isolate::Isolate,
        );
        if v8_data.base.base.IsEmpty() {
            return;
        }
        let object = Utils::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const v8_data), false);
        if object.is_null() || IsSmi_Tagged_Object(object.internal_op_deref_const_1a7e3()) {
            return;
        }
        let v8_entry = HeapSnapshotGenerator::FindEntry(
            (*this).generator_,
            object.internal_op_deref_const_1a7e3().base.ptr() as *mut rt::c_void,
        );
        if v8_entry.is_null() {
            return;
        }
        if !edge_name.empty() {
            {
                rt::temp!(t_1, basic_string<i8>);
                HeapEntry::SetNamedReference(
                    (*parent).entry(),
                    HeapGraphEdge::kInternal,
                    StringsStorage::GetCopy(
                        (*this).names_,
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(t_1.p(), edge_name, rt::zeroed!(allocator<i8>));
                            t_1.live()
                        }),
                    ),
                    v8_entry,
                    (*this).generator_,
                    HeapEntry::kOffHeapPointer,
                );
            }
        } else {
            HeapEntry::SetIndexedAutoIndexReference(
                (*parent).entry(),
                HeapGraphEdge::kElement,
                v8_entry,
                (*this).generator_,
                HeapEntry::kOffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn AddRootEdge(
        this: *mut Self,
        root: *mut HeapEntry,
        child_header: *const HeapObjectHeader,
        edge_name: *mut basic_string<i8>,
    ) {
        let child_entry = Self::GetOrCreateNode(this, child_header);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(edge_name) {
            HeapEntry::SetNamedReference(
                root,
                HeapGraphEdge::kInternal,
                StringsStorage::GetCopy((*this).names_, <basic_string<i8>>::__Cr_c_str_const_e0295(edge_name)),
                child_entry,
                (*this).generator_,
                HeapEntry::kOffHeapPointer,
            );
        } else {
            HeapEntry::SetIndexedAutoIndexReference(
                root,
                HeapGraphEdge::kElement,
                child_entry,
                (*this).generator_,
                HeapEntry::kOffHeapPointer,
            );
        }
    }

    #[inline]
    pub unsafe fn cpp_heap(this: *mut Self) -> *mut CppHeap { (*this).cpp_heap_ }

    #[inline]
    pub unsafe fn generator(this: *mut Self) -> *mut HeapSnapshotGenerator { (*this).generator_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingVisitor {
    pub base: JSVisitor,
    pub graph_builder_: *mut CppGraphBuilderImpl,
    pub parent_scope_: *const ParentScope,
    pub edge_name_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingVisitor_vtable {
    pub destroy: unsafe fn(*mut GraphBuildingVisitor),
    pub delete: unsafe fn(*mut GraphBuildingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut GraphBuildingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const GraphBuildingVisitor) -> bool,
    pub Visit: unsafe fn(*mut GraphBuildingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut GraphBuildingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut GraphBuildingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut GraphBuildingVisitor, *const TracedReferenceBase),
}

impl rt::Destroy for GraphBuildingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuildingVisitor) { GraphBuildingVisitor::dtor(this) }
}

pub static GraphBuildingVisitor_VTABLE: rt::Const<(rt::VTable<GraphBuildingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphBuildingVisitor_vtable {
            destroy: GraphBuildingVisitor::dtor,
            delete: |p0| unsafe {
                GraphBuildingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: GraphBuildingVisitor::Visit_void_ptr,
            VisitWeak: GraphBuildingVisitor::VisitWeak,
            VisitEphemeron: GraphBuildingVisitor::VisitEphemeron,
            VisitWeakContainer: GraphBuildingVisitor::VisitWeakContainer,
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            Visit_2: GraphBuildingVisitor::Visit,
        },
    },));

impl GraphBuildingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).edge_name_);
        JSVisitor::dtor(this as *mut JSVisitor);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph_builder: *mut CppGraphBuilderImpl, parent_scope: *const ParentScope) {
        *(this as *mut JSVisitor) = JSVisitor::new(VisitorFactory::CreateKey());
        (*this).base.base.vptr = &raw const GraphBuildingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph_builder_ = graph_builder;
        (*this).parent_scope_ = parent_scope;
        <basic_string<i8>>::ctor(&raw mut (*this).edge_name_);
    }

    /// C++ handling.
    #[inline]
    pub unsafe fn Visit_void_ptr(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor) {
        CppGraphBuilderImpl::AddEdge(
            (*this).graph_builder_,
            (*this).parent_scope_,
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(desc.base_object_payload),
            <basic_string<i8>>::to_string_view(&raw const (*this).edge_name_),
        );
    }

    #[inline]
    pub unsafe fn VisitWeak(
        this: *mut Self,
        p1: *const rt::c_void,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: *const rt::c_void,
    ) {
        CppGraphBuilderImpl::AddWeakEdge(
            (*this).graph_builder_,
            (*this).parent_scope_,
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(desc.base_object_payload),
            <basic_string<i8>>::to_string_view(&raw const (*this).edge_name_),
        );
    }

    #[inline]
    pub unsafe fn VisitWeakContainer(
        this: *mut Self,
        p1: *const rt::c_void,
        strong_desc: TraceDescriptor,
        p3: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: *const rt::c_void,
    ) {
        let container_header = HeapObjectHeader::internal_FromObject_void_ptr_b0838(strong_desc.base_object_payload);
        // Add an edge from the object holding the weak container to the weak
        // container itself.
        CppGraphBuilderImpl::AddEdge(
            (*this).graph_builder_,
            (*this).parent_scope_,
            container_header,
            <basic_string<i8>>::to_string_view(&raw const (*this).edge_name_),
        );
    }

    #[inline]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
        let key_header = HeapObjectHeader::internal_FromObject_void_ptr_b0838(key);
        let key_entry = CppGraphBuilderImpl::GetOrCreateNode((*this).graph_builder_, key_header);
        let key_scope = ParentScope::new(key_entry, parent_scope_type::kRegular);
        if value_desc.base_object_payload.is_null() {
            // Value does not represent an actual GarbageCollected object but rather
            // should be traced eagerly.
            rt::local!(key_visitor, Self);
            Self::ctor(key_visitor, (*this).graph_builder_, &raw const key_scope);
            let _key_visitor = rt::guard(key_visitor);
            Self::set_edge_name(key_visitor, *kEphemeronEdgeName.p());
            rt::known(value_desc.callback)(&raw mut (*key_visitor).base.base, value);
            return;
        }
        // Regular path where both key and value are GarbageCollected objects.
        let value_header = HeapObjectHeader::internal_FromObject_void_ptr_b0838(value);
        CppGraphBuilderImpl::AddEphemeronEdge((*this).graph_builder_, *(*this).parent_scope_, key_scope, value_header);
    }

    /// JS handling.
    #[inline]
    pub unsafe fn Visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        CppGraphBuilderImpl::AddEdge_TracedReferenceBase_ref(
            (*this).graph_builder_,
            (*this).parent_scope_,
            ref_,
            <basic_string<i8>>::to_string_view(&raw const (*this).edge_name_),
        );
    }

    #[inline]
    pub unsafe fn set_edge_name(this: *mut Self, edge_name: basic_string_view<i8, char_traits_i8>) {
        <basic_string<i8>>::op_assign_string_view_0(&raw mut (*this).edge_name_, edge_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassVisitor {
    pub base: JSVisitor,
    pub graph_builder_: *mut CppGraphBuilderImpl,
    pub isolate_: *mut Isolate,
    pub current_header_: *const HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassVisitor_vtable {
    pub destroy: unsafe fn(*mut PrePassVisitor),
    pub delete: unsafe fn(*mut PrePassVisitor),
    pub RegisterWeakCallback:
        unsafe fn(*mut PrePassVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const PrePassVisitor) -> bool,
    pub Visit: unsafe fn(*mut PrePassVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut PrePassVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut PrePassVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut PrePassVisitor, *const TracedReferenceBase),
}

pub static PrePassVisitor_VTABLE: rt::Const<(rt::VTable<PrePassVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrePassVisitor_vtable {
        destroy: PrePassVisitor::dtor,
        delete: |p0| unsafe {
            PrePassVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
        DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
            Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
        Visit: |p0, p1, p2| unsafe { Visitor::Visit(p0 as *mut Visitor, p1, p2) },
        VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0 as *mut Visitor, p1, p2, p3, p4) },
        VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
        VisitWeakContainer: PrePassVisitor::VisitWeakContainer,
        HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
        VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
        VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
        Visit_2: PrePassVisitor::Visit,
    },
},));

impl PrePassVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSVisitor::dtor(this as *mut JSVisitor); }

    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: JSVisitor::new(VisitorFactory::CreateKey()),
            graph_builder_: graph_builder,
            isolate_: isolate,
            current_header_: std::ptr::null::<HeapObjectHeader>(),
        };
        this.base.base.vptr = &raw const PrePassVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_current_header(this: *mut Self, header: *const HeapObjectHeader) {
        (*this).current_header_ = header;
    }

    #[inline]
    pub unsafe fn VisitWeakContainer(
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
        CppGraphBuilderImpl::RecordWeakContainer(
            (*this).graph_builder_,
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(strong_desc.base_object_payload),
            weak_desc,
        );
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        let v8_data = TracedReferenceBase::Get(ref_, (*this).isolate_ as *mut crate::include::v8_isolate::Isolate);
        if v8_data.base.base.IsEmpty() {
            return;
        }
        let back_ref = ExtractEmbedderDataBackref(
            (*this).isolate_,
            CppGraphBuilderImpl::cpp_heap((*this).graph_builder_),
            v8_data,
        );
        if back_ref.is_null() {
            return;
        }
        let back_header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(back_ref);
        if back_header as *const HeapObjectHeader != (*this).current_header_ {
            return;
        }
        let object = Utils::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const v8_data), false);
        if object.is_null() || IsSmi_Tagged_Object(object.internal_op_deref_const_1a7e3()) {
            return;
        }
        let v8_entry = HeapSnapshotGenerator::FindEntry(
            CppGraphBuilderImpl::generator((*this).graph_builder_),
            object.internal_op_deref_const_1a7e3().base.ptr() as *mut rt::c_void,
        );
        if v8_entry.is_null() {
            return;
        }
        let mut detachedness = embedder_graph_node_detachedness::kUnknown;
        let profiler = Heap::heap_profiler(Isolate::heap((*this).isolate_));
        if HeapProfiler::HasGetDetachednessCallback(profiler)
            && Data::IsValue(Local::<Data>::op_arrow(&raw const v8_data))
        {
            detachedness = HeapProfiler::GetDetachedness(profiler, v8_data.v8_As_const_432_fa655::<Value>(), 0);
        }
        CppGraphBuilderImpl::RecordWrapper(
            (*this).graph_builder_,
            (*this).current_header_,
            CppGraphBuilderImpl_WrapperInfo {
                entry: v8_entry,
                v8_object: Cast_HeapObject_Object_Tagged(
                    object.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                ),
                detachedness,
            },
        );
    }
}

/// Pre-pass to discover wrappers and weak containers before building edges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassIterator {
    pub visitor_: PrePassVisitor,
}

impl PrePassIterator {
    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, isolate: *mut Isolate) -> Self {
        Self { visitor_: PrePassVisitor::new(graph_builder, isolate) }
    }

    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::IsFree_0(header) {
            return true;
        }
        if HeapObjectHeader::IsInConstruction_0(header) {
            return true;
        }
        PrePassVisitor::set_current_header(&raw mut (*this).visitor_, header);
        HeapObjectHeader::TraceImpl_0(header, &raw mut (*this).visitor_.base.base);
        PrePassVisitor::set_current_header(&raw mut (*this).visitor_, std::ptr::null::<HeapObjectHeader>());
        true
    }
}

/// Iterating live objects to create nodes and add edges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectsIterator {
    pub graph_builder_: *mut CppGraphBuilderImpl,
}

impl LiveObjectsIterator {
    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl) -> Self { Self { graph_builder_: graph_builder } }

    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::IsFree_0(header) {
            return true;
        }
        if HeapObjectHeader::IsInConstruction_0(header) {
            // TODO(mlippautz): Handle in-construction objects.
            return true;
        }
        let entry = CppGraphBuilderImpl::GetOrCreateNode((*this).graph_builder_, header);
        let parent_scope = ParentScope::new(entry, parent_scope_type::kRegular);
        rt::local!(object_visitor, GraphBuildingVisitor);
        GraphBuildingVisitor::ctor(object_visitor, (*this).graph_builder_, &raw const parent_scope);
        let _object_visitor = rt::guard(object_visitor);
        let weak_desc = CppGraphBuilderImpl::GetWeakContainerTraceDescriptor((*this).graph_builder_, header);
        if !weak_desc.is_null() && !CppGraphBuilderImpl::IsReachableFromStack((*this).graph_builder_, header) {
            // For WeakContainers we call the weak tracing method if available.
            // WeakContainer do not need to have a callback, see
            // ProcessWeakContainer() in cppgc/marking-state.h.
            if (*weak_desc).callback.is_some() {
                rt::known((*weak_desc).callback)(
                    &raw mut (*object_visitor).base.base,
                    (*weak_desc).base_object_payload,
                );
            }
        } else {
            // For all other cases we call the regular Trace() method on that object.
            // This is the default case.
            HeapObjectHeader::TraceImpl_0(header, &raw mut (*object_visitor).base.base);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingRootVisitor {
    pub base: RootVisitorBase,
    pub graph_builder_: *mut CppGraphBuilderImpl,
    pub parent_scope_: *const ParentScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingRootVisitor_vtable {
    pub destroy: unsafe fn(*mut GraphBuildingRootVisitor),
    pub delete: unsafe fn(*mut GraphBuildingRootVisitor),
    pub VisitRoot: unsafe fn(*mut GraphBuildingRootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub VisitWeakRoot: unsafe fn(
        *mut GraphBuildingRootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

pub static GraphBuildingRootVisitor_VTABLE: rt::Const<(rt::VTable<GraphBuildingRootVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphBuildingRootVisitor_vtable {
            destroy: GraphBuildingRootVisitor::dtor,
            delete: |p0| unsafe {
                GraphBuildingRootVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRoot: |p0, p1, p2, p3| unsafe { GraphBuildingRootVisitor::VisitRoot(p0, p1, p2, rt::same_bytes(p3)) },
            VisitWeakRoot: |p0, p1, p2, p3, p4, p5| unsafe {
                RootVisitor::VisitWeakRoot(p0 as *mut RootVisitor, p1, p2, p3, p4, rt::same_bytes(p5))
            },
        },
    },));

impl GraphBuildingRootVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitorBase::dtor(this as *mut RootVisitorBase); }

    #[inline]
    pub unsafe fn new(graph_builder: *mut CppGraphBuilderImpl, parent_scope: *const ParentScope) -> Self {
        let mut this =
            Self { base: RootVisitorBase::new(), graph_builder_: graph_builder, parent_scope_: parent_scope };
        this.base.base.vptr = &raw const GraphBuildingRootVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRoot(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor, loc: SourceLocation) {
        CppGraphBuilderImpl::AddRootEdge_SourceLocation(
            (*this).graph_builder_,
            (*(*this).parent_scope_).entry(),
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(desc.base_object_payload),
            loc,
        );
    }
}

impl CppGraphBuilderImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        cpp_heap: *mut CppHeap,
        generator: *mut HeapSnapshotGenerator,
        cpp_heap_wrappers: *mut flat_hash_set_3723,
    ) {
        (*this).cpp_heap_ = cpp_heap;
        (*this).generator_ = generator;
        (*this).snapshot_ = HeapSnapshotGenerator::snapshot(generator);
        (*this).names_ = HeapProfiler::names(HeapSnapshot::profiler((*this).snapshot_));
        (*this).heap_object_map_ = HeapProfiler::heap_object_map(HeapSnapshot::profiler((*this).snapshot_));
        (*this).nodes_ = flat_hash_map_e2cb::absl_new_62f29();
        (*this).weak_containers_ = flat_hash_map_0d1d::absl_new_62f29();
        (*this).objects_reachable_from_stack_ = flat_hash_set_d04b::absl_new_5aaa5();
        (*this).cpp_heap_wrappers_ = flat_hash_set_3723::new_flat_hash_set_3723_ref(cpp_heap_wrappers);
        (*this).wrapper_map_ = flat_hash_map_9789::absl_new_62f29();
        (*this).pre_pass_done_ = false;
    }

    pub unsafe fn RecordObjectReachableFromStack(this: *mut Self, header: *const HeapObjectHeader) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const HeapObjectHeader>>::container_internal_insert_HeapObjectHeader_ptr_3141_961b8(&raw mut (*this).objects_reachable_from_stack_.base, header);
    }

    pub unsafe fn RecordWeakContainer(
        this: *mut Self,
        header: *const HeapObjectHeader,
        mut weak_desc: TraceDescriptor,
    ) {
        raw_hash_set_3842::emplace_1dbe(
            &raw mut (*this).weak_containers_.base.base,
            &mut { header },
            &raw mut weak_desc,
        );
    }

    pub unsafe fn AddRootEdge_SourceLocation(
        this: *mut Self,
        root: *mut HeapEntry,
        header: *const HeapObjectHeader,
        loc: SourceLocation,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            SourceLocation::ToString(t_1.p(), &raw const loc);
            Self::AddRootEdge(this, root, header, t_1.live());
        }
    }

    pub unsafe fn RecordTracedReferenceOnStack(this: *mut Self, root: *mut HeapEntry, object: Tagged_HeapObject) {
        let v8_entry = HeapSnapshotGenerator::FindEntry((*this).generator_, object.base.ptr() as *mut rt::c_void);
        if v8_entry.is_null() {
            return;
        }
        HeapEntry::SetIndexedAutoIndexReference(
            root,
            HeapGraphEdge::kElement,
            v8_entry,
            (*this).generator_,
            HeapEntry::kOffHeapPointer,
        );
    }

    pub unsafe fn AddEdgeForCppHeapWrapper(this: *mut Self, object: internal_Tagged_351e1<Union_JSObject_bc8a>) {
        let cpp_object = CppHeapObjectWrapper::From(object).GetCppHeapWrappable(
            IsolateForPointerCompression::new_Isolate(CppHeap::isolate((*this).cpp_heap_)),
            kAnyCppHeapPointer,
        );
        if cpp_object.is_null() {
            return;
        }
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(cpp_object);
        let it = raw_hash_set_cc36::find_HeapObjectHeader_ptr(&raw mut (*this).wrapper_map_.base.base, &{ header });
        if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashMapPolicy<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
            map_slot_type<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>,
        >(
            &raw const it,
            &raw_hash_set_cc36::end::<map_slot_type<*const HeapObjectHeader, CppGraphBuilderImpl_WrapperInfo>>(
                &raw mut (*this).wrapper_map_.base.base,
            ),
        ) && (*raw_hash_set_cc36_iterator::op_arrow(&raw const it))
            .second
            .v8_object
            .base
            .op_eq::<1>(object.base.base)
        {
            // The C++ object is already merged into a wrapper node. Avoid adding a
            // bogus self-edge on the wrapper node.
            return;
        }
        let cpp_entry = Self::GetOrCreateNode(this, header);
        let v8_entry = HeapSnapshotGenerator::FindEntry((*this).generator_, object.base.base.ptr() as *mut rt::c_void);
        if v8_entry.is_null() {
            return;
        }
        HeapEntry::SetNamedReference(
            v8_entry,
            HeapGraphEdge::kInternal,
            c"cppgc_object".as_ptr(),
            cpp_entry,
            (*this).generator_,
            HeapEntry::kOffHeapPointer,
        );
    }
}

/// Visitor adds edges from native stack roots to objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingStackVisitor {
    pub base_ConservativeTracingVisitor: ConservativeTracingVisitor,
    pub base_StackVisitor: StackVisitor,
    pub base_Visitor: Visitor,
    pub graph_builder_: *mut CppGraphBuilderImpl,
    pub root_visitor_: *mut GraphBuildingRootVisitor,
    pub traced_handles_parent_scope_: *const ParentScope,
    pub isolate_: *mut Isolate,
    pub traced_handles_scanner_: ConservativeTracedHandlesNodeScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingStackVisitor_vtable {
    pub destroy: unsafe fn(*mut GraphBuildingStackVisitor),
    pub delete: unsafe fn(*mut GraphBuildingStackVisitor),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut GraphBuildingStackVisitor, *const rt::c_void),
    pub VisitFullyConstructedConservatively: unsafe fn(*mut GraphBuildingStackVisitor, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut GraphBuildingStackVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub VisitPointer: unsafe fn(*mut GraphBuildingStackVisitor, *const rt::c_void),
}

impl rt::Destroy for GraphBuildingStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuildingStackVisitor) { GraphBuildingStackVisitor::dtor(this) }
}

pub static GraphBuildingStackVisitor_VTABLE: rt::Const<(
    rt::VTable<GraphBuildingStackVisitor_vtable>,
    rt::VTable<StackVisitor_vtable>,
    rt::VTable<Visitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphBuildingStackVisitor_vtable {
            destroy: GraphBuildingStackVisitor::dtor,
            delete: |p0| unsafe {
                GraphBuildingStackVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceConservativelyIfNeeded: |p0, p1| unsafe {
                ConservativeTracingVisitor::TraceConservativelyIfNeeded(p0 as *mut ConservativeTracingVisitor, p1)
            },
            VisitFullyConstructedConservatively: GraphBuildingStackVisitor::VisitFullyConstructedConservatively,
            VisitInConstructionConservatively: GraphBuildingStackVisitor::VisitInConstructionConservatively,
            VisitPointer: GraphBuildingStackVisitor::VisitPointer,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_StackVisitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitor_vtable {
            destroy: |p0| unsafe {
                GraphBuildingStackVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_StackVisitor))
                        as *mut GraphBuildingStackVisitor,
                )
            },
            delete: |p0| unsafe {
                GraphBuildingStackVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_StackVisitor))
                        as *mut GraphBuildingStackVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_StackVisitor)) as *mut rt::c_void
                );
            },
            VisitPointer: |p0, p1| unsafe {
                GraphBuildingStackVisitor::VisitPointer(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_StackVisitor))
                        as *mut GraphBuildingStackVisitor,
                    p1,
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_Visitor) as isize),
        type_info: std::ptr::null(),
        slots: Visitor_vtable {
            destroy: |p0| unsafe {
                GraphBuildingStackVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_Visitor))
                        as *mut GraphBuildingStackVisitor,
                )
            },
            delete: |p0| unsafe {
                GraphBuildingStackVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_Visitor))
                        as *mut GraphBuildingStackVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_Visitor)) as *mut rt::c_void
                );
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0, p1, p2) },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0) },
            Visit: |p0, p1, p2| unsafe { Visitor::Visit(p0, p1, p2) },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0, p1, p2, p3, p4) },
            VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0, p1, p2, p3) },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe { Visitor::VisitWeakContainer(p0, p1, p2, p3, p4, p5) },
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0, p1, p2, p3)
            },
        },
    },
));

impl GraphBuildingStackVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ConservativeTracingVisitor.vptr =
            &raw const GraphBuildingStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackVisitor.vptr = &raw const GraphBuildingStackVisitor_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_Visitor.vptr = &raw const GraphBuildingStackVisitor_VTABLE.0.2.slots as *const rt::Table;
        ConservativeTracedHandlesNodeScanner::dtor(&raw mut (*this).traced_handles_scanner_);
        Visitor::dtor(&raw mut (*this).base_Visitor);
        StackVisitor::dtor(&raw mut (*this).base_StackVisitor);
        ConservativeTracingVisitor::dtor(this as *mut ConservativeTracingVisitor);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        graph_builder: *mut CppGraphBuilderImpl,
        heap: *mut CppHeap,
        root_visitor: *mut GraphBuildingRootVisitor,
        traced_handles_parent_scope: *const ParentScope,
    ) {
        (*this).base_ConservativeTracingVisitor.vptr =
            &raw const GraphBuildingStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackVisitor.vptr = &raw const GraphBuildingStackVisitor_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_Visitor.vptr = &raw const GraphBuildingStackVisitor_VTABLE.0.2.slots as *const rt::Table;
        ConservativeTracingVisitor::ctor(
            this as *mut ConservativeTracingVisitor,
            heap as *mut HeapBase,
            HeapBase::page_backend(heap as *mut HeapBase),
            &raw mut (*this).base_Visitor,
        );
        (*this).base_StackVisitor = StackVisitor::new();
        (*this).base_Visitor = Visitor::new(VisitorFactory::CreateKey());
        (*this).base_ConservativeTracingVisitor.vptr =
            &raw const GraphBuildingStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackVisitor.vptr = &raw const GraphBuildingStackVisitor_VTABLE.0.1.slots as *const rt::Table;
        (*this).base_Visitor.vptr = &raw const GraphBuildingStackVisitor_VTABLE.0.2.slots as *const rt::Table;
        (*this).graph_builder_ = graph_builder;
        (*this).root_visitor_ = root_visitor;
        (*this).traced_handles_parent_scope_ = traced_handles_parent_scope;
        (*this).isolate_ = CppHeap::isolate(heap);
        ConservativeTracedHandlesNodeScanner::ctor(&raw mut (*this).traced_handles_scanner_, (*this).isolate_);
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, address: *const rt::c_void) {
        // Entry point for stack walk. The conservative visitor dispatches as
        // follows:
        // - Fully constructed objects: VisitFullyConstructedConservatively()
        // - Objects in construction: VisitInConstructionConservatively()
        ConservativeTracingVisitor::TraceConservativelyIfNeeded(this as *mut ConservativeTracingVisitor, address);
        let node =
            ConservativeTracedHandlesNodeScanner::TryFindNode(&raw const (*this).traced_handles_scanner_, address);
        if !node.is_null() {
            let object = TracedNode::object(node);
            if IsHeapObject(object) {
                CppGraphBuilderImpl::RecordTracedReferenceOnStack(
                    (*this).graph_builder_,
                    (*(*this).traced_handles_parent_scope_).entry(),
                    Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitFullyConstructedConservatively(this: *mut Self, header: *mut HeapObjectHeader) {
        Self::VisitConservatively(this, header);
    }

    #[inline]
    pub unsafe fn VisitInConstructionConservatively(
        this: *mut Self,
        header: *mut HeapObjectHeader,
        p2: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        Self::VisitConservatively(this, header);
    }

    #[inline]
    pub unsafe fn VisitConservatively(this: *mut Self, header: *const HeapObjectHeader) {
        GraphBuildingRootVisitor::VisitRoot(
            (*this).root_visitor_,
            HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
            TraceDescriptor {
                base_object_payload: HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
                callback: None,
            },
            SourceLocation::new(),
        );
        CppGraphBuilderImpl::RecordObjectReachableFromStack((*this).graph_builder_, header);
    }
}

impl CppGraphBuilderImpl {
    pub unsafe fn Run(this: *mut Self) {
        // Sweeping from a previous GC might still be running, in which case not all
        // pages have been returned to spaces yet.
        Sweeper::FinishIfRunning(HeapBase::sweeper((*this).cpp_heap_ as *mut HeapBase));
        rt::local!(no_gc, DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(
            no_gc,
            crate::include::v8_cppgc::CppHeap::GetHeapHandle(&raw mut (*(*this).cpp_heap_).base_CppHeap),
        );
        let _no_gc = rt::guard(no_gc);
        // (1) Discover all wrappers and weak containers first. This iterates over all
        // objects in the heap to find all objects traced through TraceWeakContainer()
        // and TracedReferences with back references.
        let mut pre_pass_iterator = PrePassIterator::new(this, CppHeap::isolate((*this).cpp_heap_));
        HeapVisitor::<PrePassIterator>::internal_Traverse_RawHeap_ref_07414(
            &raw mut pre_pass_iterator as *mut HeapVisitor<PrePassIterator>,
            HeapBase::raw_heap((*this).cpp_heap_ as *mut HeapBase),
        );
        // Only once we identified all wrappers we need to merge, we are allowed to
        // create HeapEntries for cppgc objects.
        (*this).pre_pass_done_ = true;
        // (2a) Visit the stack before iterating the heap. When iterating the heap we
        // need to know for weak containers whether they were reachable from stack or
        // not.
        //
        // Only add stack roots in case the callback is not run from generating a
        // snapshot without stack. This avoids adding false-positive edges when
        // conservatively scanning the stack.
        if Heap::IsGCWithMainThreadStack(Isolate::heap(CppHeap::isolate((*this).cpp_heap_))) {
            let native_stack_root = Self::AddRootNode(this, c"C++ native stack roots".as_ptr());
            let native_stack_parent_scope = ParentScope::new(native_stack_root, parent_scope_type::kRoot);
            let traced_handles_root = Self::AddRootNode(this, c"C++ native stack traced handles".as_ptr());
            let traced_handles_parent_scope = ParentScope::new(traced_handles_root, parent_scope_type::kRoot);
            let mut root_object_visitor = GraphBuildingRootVisitor::new(this, &raw const native_stack_parent_scope);
            rt::local!(stack_visitor, GraphBuildingStackVisitor);
            GraphBuildingStackVisitor::ctor(
                stack_visitor,
                this,
                (*this).cpp_heap_,
                &raw mut root_object_visitor,
                &raw const traced_handles_parent_scope,
            );
            let _stack_visitor = rt::guard(stack_visitor);
            Stack::IteratePointersUntilMarker(
                CppHeap::stack((*this).cpp_heap_),
                &raw mut (*stack_visitor).base_StackVisitor,
            );
        }
        // (2b) Add persistent roots.
        let root_node = Self::AddRootNode(this, c"C++ Persistent roots".as_ptr());
        let parent_scope = ParentScope::new(root_node, parent_scope_type::kRoot);
        let mut root_object_visitor = GraphBuildingRootVisitor::new(this, &raw const parent_scope);
        PersistentRegionBase::Iterate(
            HeapBase::GetStrongPersistentRegion((*this).cpp_heap_ as *mut HeapBase) as *mut PersistentRegionBase,
            &raw mut root_object_visitor.base.base,
        );
        {
            let root_node = Self::AddRootNode(this, c"C++ CrossThreadPersistent roots".as_ptr());
            let parent_scope = ParentScope::new(root_node, parent_scope_type::kRoot);
            let mut root_object_visitor = GraphBuildingRootVisitor::new(this, &raw const parent_scope);
            rt::local!(guard, PersistentRegionLock);
            PersistentRegionLock::ctor(guard);
            let _guard = rt::guard(guard);
            CrossThreadPersistentRegion::Iterate(
                HeapBase::GetStrongCrossThreadPersistentRegion((*this).cpp_heap_ as *mut HeapBase),
                &raw mut root_object_visitor.base.base,
            );
        }
        // (3) Iterate over all objects in the heap to create nodes and add edges.
        // Because of (1) and (2) we know which objects are weak containers and/or
        // reachable from stack.
        let mut visitor = LiveObjectsIterator::new(this);
        HeapVisitor::<LiveObjectsIterator>::internal_Traverse_RawHeap_ref_8a34d(
            &raw mut visitor as *mut HeapVisitor<LiveObjectsIterator>,
            HeapBase::raw_heap((*this).cpp_heap_ as *mut HeapBase),
        );
        // Connect each cppgc wrapper object to its corresponding cpp object.
        let mut begin_1 = raw_hash_set_9600::begin(&raw mut (*this).cpp_heap_wrappers_.base);
        let end_1 = raw_hash_set_9600::end::<internal_Tagged_351e1<Union_JSObject_bc8a>>(
            &raw mut (*this).cpp_heap_wrappers_.base,
        );
        while container_internal_op_ne_iterator_ref_iterator_ref_c0f7f::<
            FlatHashSetPolicy<internal_Tagged_351e1<Union_JSObject_bc8a>>,
            Object_Hasher,
            Object_KeyEqualSafe,
            internal_Tagged_351e1<Union_JSObject_bc8a>,
        >(&raw const begin_1, &raw const end_1)
        {
            let object = *raw_hash_set_9600_iterator::container_internal_op_deref_const_bc31f(&raw const begin_1);
            Self::AddEdgeForCppHeapWrapper(this, object);
            raw_hash_set_9600_iterator::op_inc(&raw mut begin_1);
        }
    }
}

impl CppGraphBuilder {
    /// Add the C++ snapshot directly to the heap snapshot. See CppGraphBuilderImpl
    /// for algorithm internals.
    pub unsafe fn Run(
        cpp_heap: *mut CppHeap,
        generator: *mut HeapSnapshotGenerator,
        cpp_heap_wrappers: *mut flat_hash_set_3723,
    ) {
        rt::check!(!generator.is_null(), V8_Fatal, c"(generator) != nullptr");
        rt::local!(graph_builder, CppGraphBuilderImpl);
        CppGraphBuilderImpl::ctor(graph_builder, cpp_heap, generator, cpp_heap_wrappers);
        let _graph_builder = rt::guard(graph_builder);
        CppGraphBuilderImpl::Run(graph_builder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGraphBuilder {
    pub _empty: u8,
}
