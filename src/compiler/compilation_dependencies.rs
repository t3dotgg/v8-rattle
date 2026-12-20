// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/compilation-dependencies.cc, src/compiler/compilation-dependencies.h

use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, shl, shl_2, shl_4};
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetCompilationDependencyEqual;
use crate::lib::vector::vector;
use crate::src::base::flags::{Flags, GCFlags};
use crate::src::base::hashing::{
    hash_combine_2, hash_combine_4, hash_combine_5, hash_combine_7, hash_combine_i32, hash_combine_i32_2,
    hash_combine_usize_2, hash_value_usize,
};
use crate::src::base::hashmap::TemplateHashMapImplHandleValueEqual;
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
use crate::src::base::logging::{check, check_3, check_eq, check_le_2, v8_fatal};
use crate::src::common::globals::{ACQUIRE_LOAD, GarbageCollectionReason, TAGGED_SIZE_LOG2, WhereToStart};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ArrowOperatorHelper, ContextCellRef, ContextRef, HeapObjectRef, JSFunctionRef, JSObjectRef,
    MapRef, NameRef, NativeContextRef, ObjectRef, ObjectRefHash, OddballType, OptionalJSObjectRef, OptionalMapRef,
    PropertyCellRef, RefSerializationKind, RefTraitsJSObject, ScopeInfoRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::copies::base::hashing::hash_combine_usize_i32;
use crate::src::copies::base::logging::{
    cmp_eq_impl_field_type_2, cmp_eq_impl_oddball_type, cmp_eq_impl_property_constness,
};
use crate::src::copies::lib::algorithm::sort_with_comp_map;
use crate::src::copies::lib::ostream::{endl, shl_string_2};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, ContextCellState};
use crate::src::objects::dependent_code::{DependencyGroup, DependentCode};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseNameDictionaryShape, Dictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_accessor_pair, is_heap_number, is_js_object_heap_object};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{AccessorComponent, Object};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    PropertyCellType, PropertyConstness, PropertyKind, Representation, RepresentationKind,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::UnionContextCell;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneUnorderedSet, ZoneVector};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlackTrackingPrediction {
    pub instance_size: i32,
    pub inobject_property_count: i32,
}

impl SlackTrackingPrediction {
    #[inline]
    pub unsafe fn inobject_property_count(self) -> i32 { self.inobject_property_count }

    #[inline]
    pub unsafe fn instance_size(self) -> i32 { self.instance_size }
}

/// Collects and installs dependencies of the code that is being generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencies {
    pub zone: *mut Zone,
    pub broker: *mut JSHeapBroker,
    pub dependencies:
        ZoneUnorderedSet<*const CompilationDependency, CompilationDependencyHash, CompilationDependencyEqual>,
}

impl CompilationDependencies {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedSet::<*const CompilationDependency, CompilationDependencyHash, CompilationDependencyEqual>::destroy(&raw mut (*this).dependencies);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencyHash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencyEqual {
    pub _empty: u8,
}

impl CompilationDependencies {
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).broker = broker;
        ZoneUnorderedSet::<*const CompilationDependency, CompilationDependencyHash, CompilationDependencyEqual>::construct(&raw mut (*this).dependencies, zone, 0);
        JSHeapBroker::set_dependencies(broker, this);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationDependencyKind {
    ConsistentJSFunctionView,
    ConstantInDictionaryPrototypeChain,
    ElementsKind,
    EmptyContextExtension,
    FieldConstness,
    FieldRepresentation,
    FieldType,
    GlobalProperty,
    InitialMap,
    InitialMapInstanceSizePrediction,
    NoSlackTrackingChange,
    OwnConstantDataProperty,
    OwnConstantDoubleProperty,
    OwnConstantDictionaryProperty,
    OwnConstantElement,
    Protector,
    PrototypeProperty,
    ContextCell,
    StableMap,
    Transition,
    ObjectSlotValue,
}

pub unsafe fn compilation_dependency_kind_to_string(kind: CompilationDependencyKind) -> *const i8 {
    *(COMPILATION_DEPENDENCY_KIND_TO_STRING_NAMES.p() as *const *const i8).offset(kind as isize)
}

pub static COMPILATION_DEPENDENCY_KIND_TO_STRING_NAMES: rt::Const<[*const i8; 21]> = rt::Const::new([
    c"ConsistentJSFunctionViewDependency".as_ptr(),
    c"ConstantInDictionaryPrototypeChainDependency".as_ptr(),
    c"ElementsKindDependency".as_ptr(),
    c"EmptyContextExtensionDependency".as_ptr(),
    c"FieldConstnessDependency".as_ptr(),
    c"FieldRepresentationDependency".as_ptr(),
    c"FieldTypeDependency".as_ptr(),
    c"GlobalPropertyDependency".as_ptr(),
    c"InitialMapDependency".as_ptr(),
    c"InitialMapInstanceSizePredictionDependency".as_ptr(),
    c"NoSlackTrackingChangeDependency".as_ptr(),
    c"OwnConstantDataPropertyDependency".as_ptr(),
    c"OwnConstantDoublePropertyDependency".as_ptr(),
    c"OwnConstantDictionaryPropertyDependency".as_ptr(),
    c"OwnConstantElementDependency".as_ptr(),
    c"ProtectorDependency".as_ptr(),
    c"PrototypePropertyDependency".as_ptr(),
    c"ContextCellDependency".as_ptr(),
    c"StableMapDependency".as_ptr(),
    c"TransitionDependency".as_ptr(),
    c"ObjectSlotValueDependency".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependency {
    pub vptr: *const rt::Table,
    pub kind: CompilationDependencyKind,
}

impl CompilationDependency {
    #[inline]
    pub unsafe fn new(kind: CompilationDependencyKind) -> Self {
        Self { vptr: rt::table!(COMPILATION_DEPENDENCY_VTABLE), kind }
    }

    #[inline(always)]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        ((**(this as *const *const CompilationDependencyVtable)).is_valid)(this, broker)
    }

    #[inline(always)]
    pub unsafe fn dyn_prepare_install(this: *const Self, broker: *mut JSHeapBroker) {
        ((**(this as *const *const CompilationDependencyVtable)).prepare_install)(this, broker)
    }

    #[inline]
    pub unsafe fn prepare_install(this: *const Self, broker: *mut JSHeapBroker) {}

    #[inline(always)]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        ((**(this as *const *const CompilationDependencyVtable)).install)(this, broker, deps)
    }

    #[inline]
    pub unsafe fn to_string(this: *const Self) -> *const i8 { compilation_dependency_kind_to_string((*this).kind) }

    #[inline(always)]
    pub unsafe fn hash(this: *const Self) -> usize {
        ((**(this as *const *const CompilationDependencyVtable)).hash)(this)
    }

    #[inline(always)]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        ((**(this as *const *const CompilationDependencyVtable)).equals)(this, that)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationDependencyVtable {
    pub is_valid: unsafe fn(*const CompilationDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const CompilationDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const CompilationDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const CompilationDependency) -> usize,
    pub equals: unsafe fn(*const CompilationDependency, *const CompilationDependency) -> bool,
}

pub static COMPILATION_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<CompilationDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilationDependencyVtable {
            is_valid: |p0, p1| rt::pure_virtual(),
            prepare_install: CompilationDependency::prepare_install,
            install: |p0, p1, p2| rt::pure_virtual(),
            hash: |p0| rt::pure_virtual(),
            equals: |p0, p1| rt::pure_virtual(),
        },
    },));

impl CompilationDependencyHash {
    pub unsafe fn call(this: *const Self, dep: *const CompilationDependency) -> usize {
        hash_combine_7::<CompilationDependencyKind, usize, CompilationDependencyKind>(
            (*dep).kind,
            &CompilationDependency::hash(dep),
        )
    }
}

impl CompilationDependencyEqual {
    pub unsafe fn call(
        this: *const Self,
        lhs: *const CompilationDependency,
        rhs: *const CompilationDependency,
    ) -> bool {
        (*lhs).kind == (*rhs).kind && CompilationDependency::equals(lhs, rhs)
    }
}

/// Dependencies can only be fully deduplicated immediately prior to
/// installation (because prepare_install may create the object on which the dep
/// will be installed). We gather and dedupe deps in this class, and install
/// them from here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDependencies {
    pub deps: TemplateHashMapImplHandleValueEqual,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleValueEqual {
    pub _empty: u8,
}

impl HandleValueEqual {
    #[inline]
    pub unsafe fn call(
        self,
        hash1: u32,
        hash2: u32,
        lhs: DirectHandle<UnionContextCell>,
        rhs: Handle<UnionContextCell>,
    ) -> bool {
        hash1 == hash2 && lhs.is_identical_to::<UnionContextCell>(rhs)
    }
}

impl PendingDependencies {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        TemplateHashMapImplHandleValueEqual::construct_with_initial_capacity(
            &raw mut (*this).deps,
            8,
            HandleValueEqual { _empty: 0 },
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    #[inline]
    pub unsafe fn register(this: *mut Self, object: Handle<UnionContextCell>, group: DependencyGroup) {
        // InstructionStream, which are per-local Isolate, cannot depend on objects
        // in the shared or RO heaps. Shared and RO heap dependencies are designed
        // to never invalidate assumptions. E.g., maps for shared structs do not
        // have transitions or change the shape of their fields. See
        // DependentCode::deoptimize_dependency_groups for corresponding DCHECK.
        if HeapLayout::in_writable_shared_space(object.deref_3().base)
            || HeapLayout::in_read_only_space(object.deref_3().base)
        {
            return;
        }
        Flags::<u32, u32, u32>::bitor_assign(
            &raw mut (*TemplateHashMapImplHandleValueEqual::lookup_or_insert(
                &raw mut (*this).deps,
                &raw const object,
                Self::handle_value_hash(this, DirectHandle::<UnionContextCell>::from_handle(object)),
            ))
            .value,
            group,
        );
    }

    #[inline]
    pub unsafe fn install_all(this: *mut Self, isolate: *mut Isolate, code: Handle<Code>) {
        if V8_FLAGS.predictable.to_bool() {
            Self::install_all_predictable(this, isolate, code);
            return;
        }
        // With deduplication done we no longer rely on the object address for
        // hashing.
        let mut entry = TemplateHashMapImplHandleValueEqual::start(&raw const (*this).deps);
        while !entry.is_null() {
            DependentCode::install_dependency(isolate, code, (*entry).key, (*entry).value);
            entry = TemplateHashMapImplHandleValueEqual::next(&raw const (*this).deps, entry);
        }
        TemplateHashMapImplHandleValueEqual::invalidate(&raw mut (*this).deps);
    }

    #[inline]
    pub unsafe fn install_all_predictable(this: *mut Self, isolate: *mut Isolate, code: Handle<Code>) {
        check_3!(V8_FLAGS.predictable, c"v8_flags.predictable");
        // First, guarantee predictable iteration order.
        rt::scoped!(
            vector<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>,
            entries = vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::new()
        );
        vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::reserve(
            &raw mut entries,
            TemplateHashMapImplHandleValueEqual::occupancy(&raw const (*this).deps) as usize,
        );
        let mut entry = TemplateHashMapImplHandleValueEqual::start(&raw const (*this).deps);
        while !entry.is_null() {
            vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::push_back_copy(
                &raw mut entries,
                entry,
            );
            entry = TemplateHashMapImplHandleValueEqual::next(&raw const (*this).deps, entry);
        }
        sort_with_comp_map(
            vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::begin_mut(
                &raw mut entries,
            ),
            vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::end_mut(
                &raw mut entries,
            ),
            |lhs: *const TemplateHashMapEntryMap, rhs: *const TemplateHashMapEntryMap| {
                HeapObject::ptr((*lhs).key.arrow_2().base.arrow()) < HeapObject::ptr((*rhs).key.arrow_2().base.arrow())
            },
        );
        // With deduplication done we no longer rely on the object address for
        // hashing.
        for entry in rt::values(
            vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::begin_mut(
                &raw mut entries,
            )
            .__i,
            vector::<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>::end_mut(
                &raw mut entries,
            )
            .__i,
        ) {
            DependentCode::install_dependency(isolate, code, (*entry).key, (*entry).value);
        }
        TemplateHashMapImplHandleValueEqual::invalidate(&raw mut (*this).deps);
    }

    #[inline]
    pub unsafe fn handle_value_hash(this: *mut Self, handle: DirectHandle<UnionContextCell>) -> u32 {
        hash_value_usize(HeapObject::ptr(handle.arrow().arrow_2().base.arrow())) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
    pub initial_map: MapRef,
}

impl InitialMapDependency {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, function: JSFunctionRef, initial_map: MapRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(CompilationDependencyKind::InitialMap), function, initial_map };
        this.base.vptr = rt::table!(INITIAL_MAP_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let function = DirectHandle::<JSFunction>::from_handle(JSFunctionRef::object(&raw const (*this).function));
        JSFunction::has_initial_map(function.arrow().arrow().arrow())
            && JSFunction::initial_map(function.arrow().arrow().arrow()).base.base.eq(MapRef::object(
                &raw const (*this).initial_map,
            )
            .deref()
            .base
            .base)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(MapRef::object(&raw const (*this).initial_map)),
            DependentCode::INITIAL_MAP_CHANGED_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_usize_2(h.call((*this).function.base.base.base.base), h.call((*this).initial_map.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_initial_map(that);
        ObjectRef::equals(&raw const (*this).function.base.base.base.base, (*zat).function.base.base.base.base)
            && ObjectRef::equals(&raw const (*this).initial_map.base.base, (*zat).initial_map.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapDependencyVtable {
    pub is_valid: unsafe fn(*const InitialMapDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const InitialMapDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const InitialMapDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const InitialMapDependency) -> usize,
    pub equals: unsafe fn(*const InitialMapDependency, *const CompilationDependency) -> bool,
}

pub static INITIAL_MAP_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<InitialMapDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InitialMapDependencyVtable {
            is_valid: InitialMapDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: InitialMapDependency::install,
            hash: InitialMapDependency::hash,
            equals: InitialMapDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypePropertyDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
    pub prototype: ObjectRef,
}

impl PrototypePropertyDependency {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, function: JSFunctionRef, prototype: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::PrototypeProperty),
            function,
            prototype,
        };
        this.base.vptr = rt::table!(PROTOTYPE_PROPERTY_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let function = DirectHandle::<JSFunction>::from_handle(JSFunctionRef::object(&raw const (*this).function));
        JSFunction::has_prototype_slot(function.arrow().arrow().arrow())
            && JSFunction::has_instance_prototype(function.arrow().arrow().arrow())
            && !JSFunction::prototype_requires_runtime_lookup(function.arrow().arrow().arrow())
            && JSFunction::instance_prototype(function.arrow().arrow().arrow()).base.base.eq(ObjectRef::object(
                &raw const (*this).prototype,
            )
            .deref_object()
            .base)
    }

    #[inline]
    pub unsafe fn prepare_install(this: *const Self, broker: *mut JSHeapBroker) {
        let function = DirectHandle::<JSFunction>::from_handle(JSFunctionRef::object(&raw const (*this).function));
        if !JSFunction::has_initial_map(function.arrow().arrow().arrow()) {
            JSFunction::ensure_has_initial_map(JSHeapBroker::isolate(broker), function);
        }
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let function = DirectHandle::<JSFunction>::from_handle(JSFunctionRef::object(&raw const (*this).function));
        check!(JSFunction::has_initial_map(function.arrow().arrow().arrow()), c"function->has_initial_map()");
        let initial_map = Handle::<Map>::with_object(
            JSFunction::initial_map(function.arrow().arrow().arrow()),
            JSHeapBroker::isolate(broker),
        );
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(initial_map),
            DependentCode::INITIAL_MAP_CHANGED_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_usize_2(h.call((*this).function.base.base.base.base), h.call((*this).prototype))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_prototype_property(that);
        ObjectRef::equals(&raw const (*this).function.base.base.base.base, (*zat).function.base.base.base.base)
            && ObjectRef::equals(&raw const (*this).prototype, (*zat).prototype)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypePropertyDependencyVtable {
    pub is_valid: unsafe fn(*const PrototypePropertyDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const PrototypePropertyDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const PrototypePropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const PrototypePropertyDependency) -> usize,
    pub equals: unsafe fn(*const PrototypePropertyDependency, *const CompilationDependency) -> bool,
}

pub static PROTOTYPE_PROPERTY_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<PrototypePropertyDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrototypePropertyDependencyVtable {
            is_valid: PrototypePropertyDependency::is_valid,
            prepare_install: PrototypePropertyDependency::prepare_install,
            install: PrototypePropertyDependency::install,
            hash: PrototypePropertyDependency::hash,
            equals: PrototypePropertyDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StableMapDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
}

impl StableMapDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::StableMap), map };
        this.base.vptr = rt::table!(STABLE_MAP_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        // TODO(v8:11670): Consider turn this back into a CHECK inside the
        // constructor and depend_on_stable_map, if possible in light of concurrent
        // heap state modifications.
        !Map::is_dictionary_map(MapRef::object(&raw const (*this).map).arrow().arrow())
            && Map::is_stable(MapRef::object(&raw const (*this).map).arrow().arrow())
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(MapRef::object(&raw const (*this).map)),
            DependentCode::PROTOTYPE_CHECK_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2::<usize, usize>(h.call((*this).map.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_stable_map(that);
        ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StableMapDependencyVtable {
    pub is_valid: unsafe fn(*const StableMapDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const StableMapDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const StableMapDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const StableMapDependency) -> usize,
    pub equals: unsafe fn(*const StableMapDependency, *const CompilationDependency) -> bool,
}

pub static STABLE_MAP_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<StableMapDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StableMapDependencyVtable {
            is_valid: StableMapDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: StableMapDependency::install,
            hash: StableMapDependency::hash,
            equals: StableMapDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInDictionaryPrototypeChainDependency {
    pub base: CompilationDependency,
    pub receiver_map: MapRef,
    pub property_name: NameRef,
    pub constant: ObjectRef,
    pub kind: PropertyKind,
}

impl ConstantInDictionaryPrototypeChainDependency {
    #[inline]
    pub unsafe fn new(receiver_map: MapRef, property_name: NameRef, constant: ObjectRef, kind: PropertyKind) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::ConstantInDictionaryPrototypeChain),
            receiver_map,
            property_name,
            constant,
            kind,
        };
        this.base.vptr = rt::table!(CONSTANT_IN_DICTIONARY_PROTOTYPE_CHAIN_DEPENDENCY_VTABLE);
        this
    }

    /// Checks that |constant| is still the value of accessing |property_name|
    /// starting at |receiver_map|.
    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Self::get_holder_if_valid(this, broker).base.is_null()
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let isolate = JSHeapBroker::isolate(broker);
        let holder = DirectHandle::<JSObject>::from_handle(Self::get_holder_if_valid(this, broker).to_handle_checked());
        let mut map = MapRef::object(&raw const (*this).receiver_map);
        while Map::prototype(map.arrow().arrow()).base.base.ne(holder.deref().base.base) {
            map =
                handle::<Tagged<Map>, Map>(HeapObject::map(Map::prototype(map.arrow().arrow()).base.arrow()), isolate);
            PendingDependencies::register(
                deps,
                Handle::<UnionContextCell>::from_handle::<Map>(map),
                DependentCode::PROTOTYPE_CHECK_GROUP,
            );
        }
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(handle::<Tagged<Map>, Map>(
                HeapObject::map(Map::prototype(map.arrow().arrow()).base.arrow()),
                isolate,
            )),
            DependentCode::PROTOTYPE_CHECK_GROUP,
        );
    }

    /// If the dependency is still valid, returns holder of the constant. Otherwise
    /// returns null.
    /// TODO(neis) Currently, invoking is_valid and then Install duplicates the call
    /// to get_holder_if_valid. Instead, consider letting is_valid change the state
    /// (and store the holder), or merge is_valid and Install.
    #[inline]
    pub unsafe fn get_holder_if_valid(this: *const Self, broker: *mut JSHeapBroker) -> MaybeHandle<JSObject> {
        let mut isolate = JSHeapBroker::isolate(broker);
        let mut prototype = Map::prototype(MapRef::object(&raw const (*this).receiver_map).arrow().arrow()).base;
        let try_load = GetHolderIfValidClosure { this_: this, isolate: &raw mut isolate };
        // TODO(jkummerow): Consider supporting Wasm structs in this loop (by
        // skipping over them) if that becomes a relevant use case.
        while is_js_object_heap_object(prototype) {
            // We only care about JSObjects because that's the only type of holder
            // (and types of prototypes on the chain to the holder) that
            // AccessInfoFactory::compute_property_access_info allows.
            let object = cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(prototype);
            // We only support dictionary mode prototypes on the chain for this kind
            // of dependency.
            check!(
                !JSReceiver::has_fast_properties(object.arrow() as *const JSReceiver),
                c"!object->HasFastProperties()"
            );
            let result = GetHolderIfValidClosure::call(
                &raw const try_load,
                JSReceiver::property_dictionary(object.arrow() as *const JSReceiver),
            );
            if matches!(result, ValidationResult::FoundCorrect) {
                return MaybeHandle::from_handle::<JSObject>(handle::<Tagged<JSObject>, JSObject>(object, isolate));
            } else if matches!(result, ValidationResult::FoundIncorrect) {
                return MaybeHandle::new();
            }
            // In case of kNotFound, continue walking up the chain.
            prototype = Map::prototype(HeapObject::map(object.arrow() as *const HeapObject).arrow()).base;
        }
        MaybeHandle::new()
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValidationResult {
    FoundCorrect,
    FoundIncorrect,
    NotFound,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetHolderIfValidClosure {
    pub this_: *const ConstantInDictionaryPrototypeChainDependency,
    pub isolate: *mut *mut Isolate,
}

impl GetHolderIfValidClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, dictionary: Tagged<NameDictionary>) -> ValidationResult {
        let entry = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
            DirectHandle<Name>,
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            BaseNameDictionaryShape,
            BaseNameDictionaryShape,
        >(
            dictionary.arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
            *(*this).isolate,
            DirectHandle::<Name>::from_handle(NameRef::object(&raw const (*(*this).this_).property_name)),
        );
        if entry.is_not_found() {
            return ValidationResult::NotFound;
        }
        let details = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
            dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            entry,
        );
        if !matches!(details.constness(), PropertyConstness::Const) {
            return ValidationResult::FoundIncorrect;
        }
        let dictionary_value = Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<
            { NameDictionary::ENTRY_VALUE_INDEX },
        >(
            dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry
        );
        // We must be able to detect the case that the property |property_name|
        // of |holder| was originally a plain function |constant| (when creating
        // this dependency) and has since become an accessor whose getter is
        // |constant|. Therefore, we cannot just look at the property kind of
        // |details|, because that reflects the current situation, not the one
        // when creating this dependency.
        if details.kind() != (*(*this).this_).kind {
            return ValidationResult::FoundIncorrect;
        }
        let value: TaggedObject = if matches!((*(*this).this_).kind, PropertyKind::Accessor) {
            if !is_accessor_pair(dictionary_value) {
                return ValidationResult::FoundIncorrect;
            }
            // Only supporting loading at the moment, so we only ever want the
            // getter.
            AccessorPair::get(
                cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(dictionary_value).arrow(),
                AccessorComponent::ACCESSOR_GETTER,
            )
        } else {
            dictionary_value
        };
        if value.base.eq(ObjectRef::object(&raw const (*(*this).this_).constant).deref_object().base) {
            ValidationResult::FoundCorrect
        } else {
            ValidationResult::FoundIncorrect
        }
    }
}

impl ConstantInDictionaryPrototypeChainDependency {
    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_4::<usize, *const usize, *const usize, i32, usize, usize>(
            h.call((*this).receiver_map.base.base),
            &h.call((*this).property_name.base.base),
            &h.call((*this).constant),
            &((*this).kind as i32),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_constant_in_dictionary_prototype_chain(that);
        ObjectRef::equals(&raw const (*this).receiver_map.base.base, (*zat).receiver_map.base.base)
            && ObjectRef::equals(&raw const (*this).property_name.base.base, (*zat).property_name.base.base)
            && ObjectRef::equals(&raw const (*this).constant, (*zat).constant)
            && (*this).kind == (*zat).kind
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantInDictionaryPrototypeChainDependencyVtable {
    pub is_valid: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *mut JSHeapBroker),
    pub install:
        unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency) -> usize,
    pub equals: unsafe fn(*const ConstantInDictionaryPrototypeChainDependency, *const CompilationDependency) -> bool,
}

pub static CONSTANT_IN_DICTIONARY_PROTOTYPE_CHAIN_DEPENDENCY_VTABLE: rt::Const<(
    rt::VTable<ConstantInDictionaryPrototypeChainDependencyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantInDictionaryPrototypeChainDependencyVtable {
        is_valid: ConstantInDictionaryPrototypeChainDependency::is_valid,
        prepare_install: |p0, p1| unsafe {
            CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
        },
        install: ConstantInDictionaryPrototypeChainDependency::install,
        hash: ConstantInDictionaryPrototypeChainDependency::hash,
        equals: ConstantInDictionaryPrototypeChainDependency::equals,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDataPropertyDependency {
    pub base: CompilationDependency,
    pub broker: *mut JSHeapBroker,
    pub holder: JSObjectRef,
    pub map: MapRef,
    pub index: FieldIndex,
    pub value: ObjectRef,
}

impl OwnConstantDataPropertyDependency {
    #[inline]
    pub unsafe fn new(
        broker: *mut JSHeapBroker,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: ObjectRef,
    ) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::OwnConstantDataProperty),
            broker,
            holder,
            map,
            index,
            value,
        };
        this.base.vptr = rt::table!(OWN_CONSTANT_DATA_PROPERTY_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(JSObjectRef::object(&raw const (*this).holder).arrow().arrow() as *const HeapObject)
            .base
            .base
            .ne(MapRef::object(&raw const (*this).map).deref().base.base)
        {
            if JSHeapBroker::tracing_enabled((*this).broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                shl::<StdoutStream, 24>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), (*this).broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Map change detected in \0"),
                                                ),
                                                JSObjectRef::object(&raw const (*this).holder),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                472,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        let current_value = JSObject::raw_fast_property_at(
            JSObjectRef::object(&raw const (*this).holder).arrow().arrow(),
            (*this).index,
        )
        .base;
        let used_value = ObjectRef::object(&raw const (*this).value).deref_object();
        if current_value.base.ne(used_value.base) {
            if JSHeapBroker::tracing_enabled((*this).broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_2::<StdoutStream, i32>(
                                                shl::<StdoutStream, 16>(
                                                    shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                        shl::<StdoutStream, 36>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), (*this).broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"Constant property value changed in \0"),
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder),
                                                    ),
                                                    rt::literal(b" at FieldIndex \0"),
                                                ),
                                                (*this).index.property_index(),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                481,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_4::<usize, *const usize, *const usize, usize, usize, usize>(
            h.call((*this).holder.base.base.base),
            &h.call((*this).map.base.base),
            &(*this).index.bit_field(),
            &h.call((*this).value),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_own_constant_data_property(that);
        ObjectRef::equals(&raw const (*this).holder.base.base.base, (*zat).holder.base.base.base)
            && ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
            && (*this).index.eq((*zat).index)
            && ObjectRef::equals(&raw const (*this).value, (*zat).value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDataPropertyDependencyVtable {
    pub is_valid: unsafe fn(*const OwnConstantDataPropertyDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const OwnConstantDataPropertyDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const OwnConstantDataPropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const OwnConstantDataPropertyDependency) -> usize,
    pub equals: unsafe fn(*const OwnConstantDataPropertyDependency, *const CompilationDependency) -> bool,
}

pub static OWN_CONSTANT_DATA_PROPERTY_DEPENDENCY_VTABLE: rt::Const<(
    rt::VTable<OwnConstantDataPropertyDependencyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwnConstantDataPropertyDependencyVtable {
        is_valid: OwnConstantDataPropertyDependency::is_valid,
        prepare_install: |p0, p1| unsafe {
            CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
        },
        install: OwnConstantDataPropertyDependency::install,
        hash: OwnConstantDataPropertyDependency::hash,
        equals: OwnConstantDataPropertyDependency::equals,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDoublePropertyDependency {
    pub base: CompilationDependency,
    pub broker: *mut JSHeapBroker,
    pub holder: JSObjectRef,
    pub map: MapRef,
    pub index: FieldIndex,
    pub value: Float64,
}

impl OwnConstantDoublePropertyDependency {
    #[inline]
    pub unsafe fn new(
        broker: *mut JSHeapBroker,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: Float64,
    ) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::OwnConstantDoubleProperty),
            broker,
            holder,
            map,
            index,
            value,
        };
        this.base.vptr = rt::table!(OWN_CONSTANT_DOUBLE_PROPERTY_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(JSObjectRef::object(&raw const (*this).holder).arrow().arrow() as *const HeapObject)
            .base
            .base
            .ne(MapRef::object(&raw const (*this).map).deref().base.base)
        {
            if JSHeapBroker::tracing_enabled((*this).broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                shl::<StdoutStream, 24>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), (*this).broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Map change detected in \0"),
                                                ),
                                                JSObjectRef::object(&raw const (*this).holder),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                526,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        let current_value = JSObject::raw_fast_property_at(
            JSObjectRef::object(&raw const (*this).holder).arrow().arrow(),
            (*this).index,
        )
        .base;
        let used_value = (*this).value;
        // Compare doubles by bit pattern.
        if !is_heap_number(current_value)
            || HeapNumber::value_as_bits(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(current_value).arrow(),
            ) != used_value.get_bits()
        {
            if JSHeapBroker::tracing_enabled((*this).broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_2::<StdoutStream, i32>(
                                                shl::<StdoutStream, 16>(
                                                    shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                        shl::<StdoutStream, 43>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), (*this).broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(
                                                                b"Constant Double property value changed in \0",
                                                            ),
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder),
                                                    ),
                                                    rt::literal(b" at FieldIndex \0"),
                                                ),
                                                (*this).index.property_index(),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                539,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_4::<usize, *const usize, *const usize, usize, usize, usize>(
            h.call((*this).holder.base.base.base),
            &h.call((*this).map.base.base),
            &(*this).index.bit_field(),
            &(*this).value.get_bits(),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_own_constant_double_property(that);
        ObjectRef::equals(&raw const (*this).holder.base.base.base, (*zat).holder.base.base.base)
            && ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
            && (*this).index.eq((*zat).index)
            && (*this).value.get_bits() == (*zat).value.get_bits()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDoublePropertyDependencyVtable {
    pub is_valid: unsafe fn(*const OwnConstantDoublePropertyDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const OwnConstantDoublePropertyDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const OwnConstantDoublePropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const OwnConstantDoublePropertyDependency) -> usize,
    pub equals: unsafe fn(*const OwnConstantDoublePropertyDependency, *const CompilationDependency) -> bool,
}

pub static OWN_CONSTANT_DOUBLE_PROPERTY_DEPENDENCY_VTABLE: rt::Const<(
    rt::VTable<OwnConstantDoublePropertyDependencyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwnConstantDoublePropertyDependencyVtable {
        is_valid: OwnConstantDoublePropertyDependency::is_valid,
        prepare_install: |p0, p1| unsafe {
            CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
        },
        install: OwnConstantDoublePropertyDependency::install,
        hash: OwnConstantDoublePropertyDependency::hash,
        equals: OwnConstantDoublePropertyDependency::equals,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDictionaryPropertyDependency {
    pub base: CompilationDependency,
    pub holder: JSObjectRef,
    pub map: MapRef,
    pub index: InternalIndex,
    pub value: ObjectRef,
}

impl OwnConstantDictionaryPropertyDependency {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, holder: JSObjectRef, index: InternalIndex, value: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::OwnConstantDictionaryProperty),
            holder,
            map: HeapObjectRef::map(&raw const holder.base.base, broker),
            index,
            value,
        };
        this.base.vptr = rt::table!(OWN_CONSTANT_DICTIONARY_PROPERTY_DEPENDENCY_VTABLE);
        // We depend on map() being cached.
        const { assert!(RefTraitsJSObject::REF_SERIALIZATION_KIND as i32 != RefSerializationKind::NeverSerialized as i32) };
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if HeapObject::map(JSObjectRef::object(&raw const (*this).holder).arrow().arrow() as *const HeapObject)
            .base
            .base
            .ne(MapRef::object(&raw const (*this).map).deref().base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                shl::<StdoutStream, 24>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Map change detected in \0"),
                                                ),
                                                JSObjectRef::object(&raw const (*this).holder),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                589,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        let mut maybe_value = JSObject::dictionary_property_at_js_object(
            DirectHandle::<JSObject>::from_handle(JSObjectRef::object(&raw const (*this).holder)),
            (*this).index,
            Isolate::heap_mut(JSHeapBroker::isolate(broker)),
        );
        if !maybe_value.to_bool() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_2::<StdoutStream, i32>(
                                                shl::<StdoutStream, 50>(
                                                    shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                        shl::<StdoutStream, 9>(
                                                            shl_string_2(t.live(), {
                                                                JSHeapBroker::trace(t_2.p(), broker);
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder),
                                                    ),
                                                    rt::literal(b"has a value that might not safe to read at index \0"),
                                                ),
                                                (*this).index.as_int(),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                600,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        let object = &raw const (*optional::<TaggedObject>::deref_mut(&raw mut maybe_value)).base;
        let a = ObjectRef::object(&raw const (*this).value).deref_object().base;
        if (*object).ne(a) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_2::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 47>(
                                        shl::<StdoutStream, 3>(
                                            shl_2::<StdoutStream, i32>(
                                                shl::<StdoutStream, 19>(
                                                    shl_4::<StdoutStream, Handle<JSObject>, JSObject>(
                                                        shl::<StdoutStream, 36>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"Constant property value changed in \0"),
                                                        ),
                                                        JSObjectRef::object(&raw const (*this).holder),
                                                    ),
                                                    rt::literal(b" at InternalIndex \0"),
                                                ),
                                                (*this).index.as_int(),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                608,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_4::<usize, *const usize, *const usize, usize, usize, usize>(
            h.call((*this).holder.base.base.base),
            &h.call((*this).map.base.base),
            &(*this).index.raw_value(),
            &h.call((*this).value),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_own_constant_dictionary_property(that);
        ObjectRef::equals(&raw const (*this).holder.base.base.base, (*zat).holder.base.base.base)
            && ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
            && (*this).index.eq((*zat).index)
            && ObjectRef::equals(&raw const (*this).value, (*zat).value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantDictionaryPropertyDependencyVtable {
    pub is_valid: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const OwnConstantDictionaryPropertyDependency) -> usize,
    pub equals: unsafe fn(*const OwnConstantDictionaryPropertyDependency, *const CompilationDependency) -> bool,
}

pub static OWN_CONSTANT_DICTIONARY_PROPERTY_DEPENDENCY_VTABLE: rt::Const<(
    rt::VTable<OwnConstantDictionaryPropertyDependencyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OwnConstantDictionaryPropertyDependencyVtable {
        is_valid: OwnConstantDictionaryPropertyDependency::is_valid,
        prepare_install: |p0, p1| unsafe {
            CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
        },
        install: OwnConstantDictionaryPropertyDependency::install,
        hash: OwnConstantDictionaryPropertyDependency::hash,
        equals: OwnConstantDictionaryPropertyDependency::equals,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsistentJSFunctionViewDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
}

impl ConsistentJSFunctionViewDependency {
    #[inline]
    pub unsafe fn new(function: JSFunctionRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(CompilationDependencyKind::ConsistentJSFunctionView), function };
        this.base.vptr = rt::table!(CONSISTENT_JS_FUNCTION_VIEW_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        JSFunctionRef::is_consistent_with_heap_state(&raw const (*this).function, broker)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2::<usize, usize>(h.call((*this).function.base.base.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_consistent_js_function_view(that);
        ObjectRef::equals(&raw const (*this).function.base.base.base.base, (*zat).function.base.base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsistentJSFunctionViewDependencyVtable {
    pub is_valid: unsafe fn(*const ConsistentJSFunctionViewDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const ConsistentJSFunctionViewDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const ConsistentJSFunctionViewDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const ConsistentJSFunctionViewDependency) -> usize,
    pub equals: unsafe fn(*const ConsistentJSFunctionViewDependency, *const CompilationDependency) -> bool,
}

pub static CONSISTENT_JS_FUNCTION_VIEW_DEPENDENCY_VTABLE: rt::Const<(
    rt::VTable<ConsistentJSFunctionViewDependencyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsistentJSFunctionViewDependencyVtable {
        is_valid: ConsistentJSFunctionViewDependency::is_valid,
        prepare_install: |p0, p1| unsafe {
            CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
        },
        install: ConsistentJSFunctionViewDependency::install,
        hash: ConsistentJSFunctionViewDependency::hash,
        equals: ConsistentJSFunctionViewDependency::equals,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
}

impl TransitionDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::Transition), map };
        this.base.vptr = rt::table!(TRANSITION_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Map::is_deprecated(MapRef::object(&raw const (*this).map).arrow().arrow())
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(MapRef::object(&raw const (*this).map)),
            DependentCode::TRANSITION_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2::<usize, usize>(h.call((*this).map.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_transition(that);
        ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionDependencyVtable {
    pub is_valid: unsafe fn(*const TransitionDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const TransitionDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const TransitionDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const TransitionDependency) -> usize,
    pub equals: unsafe fn(*const TransitionDependency, *const CompilationDependency) -> bool,
}

pub static TRANSITION_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<TransitionDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TransitionDependencyVtable {
            is_valid: TransitionDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: TransitionDependency::install,
            hash: TransitionDependency::hash,
            equals: TransitionDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldRepresentationDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
    pub owner: MapRef,
    pub descriptor: InternalIndex,
    pub representation: Representation,
}

impl FieldRepresentationDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex, representation: Representation) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::FieldRepresentation),
            map,
            owner,
            descriptor,
            representation,
        };
        this.base.vptr = rt::table!(FIELD_REPRESENTATION_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if Map::is_deprecated(MapRef::object(&raw const (*this).map).arrow().arrow()) {
            return false;
        }
        (*this).representation.equals(
            DescriptorArray::get_details(
                Map::instance_descriptors(MapRef::object(&raw const (*this).map).arrow().arrow()).arrow(),
                (*this).descriptor,
            )
            .representation(),
        )
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner);
        check!(!Map::is_deprecated(owner.arrow().arrow()), c"!owner->is_deprecated()");
        check!(
            (*this).representation.equals(
                DescriptorArray::get_details(
                    Map::instance_descriptors(owner.arrow().arrow()).arrow(),
                    (*this).descriptor
                )
                .representation()
            ),
            c"representation_.Equals(owner->instance_descriptors() ->GetDetails(descriptor_) .representation())"
        );
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(owner),
            DependentCode::FIELD_REPRESENTATION_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_i32::<usize, RepresentationKind>(
            h.call((*this).map.base.base),
            &(*this).descriptor.as_int(),
            &(*this).representation.kind(),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_field_representation(that);
        ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
            && (*this).descriptor.eq((*zat).descriptor)
            && (*this).representation.equals((*zat).representation)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldRepresentationDependencyVtable {
    pub is_valid: unsafe fn(*const FieldRepresentationDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const FieldRepresentationDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const FieldRepresentationDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const FieldRepresentationDependency) -> usize,
    pub equals: unsafe fn(*const FieldRepresentationDependency, *const CompilationDependency) -> bool,
}

pub static FIELD_REPRESENTATION_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<FieldRepresentationDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldRepresentationDependencyVtable {
            is_valid: FieldRepresentationDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: FieldRepresentationDependency::install,
            hash: FieldRepresentationDependency::hash,
            equals: FieldRepresentationDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
    pub owner: MapRef,
    pub descriptor: InternalIndex,
    pub type_: ObjectRef,
}

impl FieldTypeDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex, type_: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::FieldType),
            map,
            owner,
            descriptor,
            type_,
        };
        this.base.vptr = rt::table!(FIELD_TYPE_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if Map::is_deprecated(MapRef::object(&raw const (*this).map).arrow().arrow()) {
            return false;
        }
        ObjectRef::object(&raw const (*this).type_).deref_object().base.eq(DescriptorArray::get_field_type(
            Map::instance_descriptors(MapRef::object(&raw const (*this).map).arrow().arrow()).arrow(),
            (*this).descriptor,
        )
        .base
        .base)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner);
        check!(!Map::is_deprecated(owner.arrow().arrow()), c"!owner->is_deprecated()");
        let _cmp = cmp_eq_impl_field_type_2(
            ObjectRef::object(&raw const (*this).type_).deref_object(),
            DescriptorArray::get_field_type(
                Map::instance_descriptors(owner.arrow().arrow()).arrow(),
                (*this).descriptor,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*type_.object() == owner->instance_descriptors()->GetFieldType(descriptor_)");
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(owner),
            DependentCode::FIELD_TYPE_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_i32::<usize, usize>(
            h.call((*this).map.base.base),
            &(*this).descriptor.as_int(),
            &h.call((*this).type_),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_field_type(that);
        ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
            && (*this).descriptor.eq((*zat).descriptor)
            && ObjectRef::equals(&raw const (*this).type_, (*zat).type_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeDependencyVtable {
    pub is_valid: unsafe fn(*const FieldTypeDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const FieldTypeDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const FieldTypeDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const FieldTypeDependency) -> usize,
    pub equals: unsafe fn(*const FieldTypeDependency, *const CompilationDependency) -> bool,
}

pub static FIELD_TYPE_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<FieldTypeDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldTypeDependencyVtable {
            is_valid: FieldTypeDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: FieldTypeDependency::install,
            hash: FieldTypeDependency::hash,
            equals: FieldTypeDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldConstnessDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
    pub owner: MapRef,
    pub descriptor: InternalIndex,
}

impl FieldConstnessDependency {
    #[inline]
    pub unsafe fn new(map: MapRef, owner: MapRef, descriptor: InternalIndex) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::FieldConstness),
            map,
            owner,
            descriptor,
        };
        this.base.vptr = rt::table!(FIELD_CONSTNESS_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if Map::is_deprecated(MapRef::object(&raw const (*this).map).arrow().arrow()) {
            return false;
        }
        matches!(
            DescriptorArray::get_details(
                Map::instance_descriptors(MapRef::object(&raw const (*this).map).arrow().arrow()).arrow(),
                (*this).descriptor
            )
            .constness(),
            PropertyConstness::Const
        )
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        let owner = MapRef::object(&raw const (*this).owner);
        check!(!Map::is_deprecated(owner.arrow().arrow()), c"!owner->is_deprecated()");
        let _cmp = cmp_eq_impl_property_constness(
            PropertyConstness::Const,
            DescriptorArray::get_details(Map::instance_descriptors(owner.arrow().arrow()).arrow(), (*this).descriptor)
                .constness(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"PropertyConstness::kConst == owner->instance_descriptors()->GetDetails(descriptor_).constness()"
        );
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<Map>(owner),
            DependentCode::FIELD_CONST_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_i32_2::<usize>(h.call((*this).map.base.base), &(*this).descriptor.as_int())
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_field_constness(that);
        ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
            && (*this).descriptor.eq((*zat).descriptor)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldConstnessDependencyVtable {
    pub is_valid: unsafe fn(*const FieldConstnessDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const FieldConstnessDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const FieldConstnessDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const FieldConstnessDependency) -> usize,
    pub equals: unsafe fn(*const FieldConstnessDependency, *const CompilationDependency) -> bool,
}

pub static FIELD_CONSTNESS_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<FieldConstnessDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldConstnessDependencyVtable {
            is_valid: FieldConstnessDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: FieldConstnessDependency::install,
            hash: FieldConstnessDependency::hash,
            equals: FieldConstnessDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalPropertyDependency {
    pub base: CompilationDependency,
    pub cell: PropertyCellRef,
    pub type_: PropertyCellType,
    pub read_only: bool,
    /// Snapshotted value map for ConstantType heap objects; empty otherwise.
    pub value_map: OptionalMapRef,
}

impl GlobalPropertyDependency {
    #[inline]
    pub unsafe fn new(
        cell: PropertyCellRef,
        type_: PropertyCellType,
        read_only: bool,
        value_map: OptionalMapRef,
    ) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::GlobalProperty),
            cell,
            type_,
            read_only,
            value_map,
        };
        this.base.vptr = rt::table!(GLOBAL_PROPERTY_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let cell = DirectHandle::<PropertyCell>::from_handle(PropertyCellRef::object(&raw const (*this).cell));
        // The dependency is never valid if the cell is 'invalidated'. This is
        // marked by setting the value to the hole.
        if PropertyCell::value(cell.arrow().arrow().arrow()).base.eq(
            FactoryBase::<Factory>::property_cell_hole_value::<Isolate>(
                Isolate::factory(JSHeapBroker::isolate(broker)) as *mut FactoryBase<Factory>,
            )
            .deref()
            .base
            .base,
        ) {
            return false;
        }
        if (*this).type_ != PropertyCell::property_details(cell.arrow().arrow().arrow()).cell_type()
            || (*this).read_only != PropertyCell::property_details(cell.arrow().arrow().arrow()).is_read_only()
        {
            return false;
        }
        // A same-map store can replace the value between the broker's read of the
        // value and its read of the value's map. The replaced object can then
        // transition without changing the cell details, and the recorded map stays
        // stable, so neither existing check catches it.
        if (*this).value_map.has_value() {
            let value = PropertyCell::value(cell.arrow().arrow().arrow());
            if !is_heap_object(value)
                || HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value).arrow())
                    .base
                    .base
                    .ne(MapRef::object(ArrowOperatorHelper::<MapRef>::arrow(&mut (*this).value_map.arrow()))
                        .deref()
                        .base
                        .base)
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, string);
                        StdoutStream::construct(t.p());
                        ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_2::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 47>(
                                            shl::<StdoutStream, 3>(
                                                shl_4::<StdoutStream, DirectHandle<PropertyCell>, PropertyCell>(
                                                    shl::<StdoutStream, 30>(
                                                        shl::<StdoutStream, 9>(
                                                            shl_string_2(t.live(), {
                                                                JSHeapBroker::trace(t_2.p(), broker);
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Value map change detected in \0"),
                                                    ),
                                                    cell,
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/compilation-dependencies.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    869,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl),
                        );
                    }
                }
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<PropertyCell>(PropertyCellRef::object(&raw const (*this).cell)),
            DependentCode::PROPERTY_CELL_CHANGED_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_usize_i32(
            h.call((*this).cell.base.base),
            &((*this).type_ as i32),
            &raw const (*this).read_only,
            &if (*this).value_map.has_value() { h.call((*this).value_map.deref().base.base) } else { 0 },
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_global_property(that);
        if (*this).value_map.has_value() != (*zat).value_map.has_value() {
            return false;
        }
        if (*this).value_map.has_value()
            && !ObjectRef::equals(
                ArrowOperatorHelper::<MapRef>::arrow(&mut (*this).value_map.arrow()) as *const ObjectRef,
                (*zat).value_map.deref().base.base,
            )
        {
            return false;
        }
        ObjectRef::equals(&raw const (*this).cell.base.base, (*zat).cell.base.base)
            && (*this).type_ == (*zat).type_
            && (*this).read_only == (*zat).read_only
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalPropertyDependencyVtable {
    pub is_valid: unsafe fn(*const GlobalPropertyDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const GlobalPropertyDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const GlobalPropertyDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const GlobalPropertyDependency) -> usize,
    pub equals: unsafe fn(*const GlobalPropertyDependency, *const CompilationDependency) -> bool,
}

pub static GLOBAL_PROPERTY_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<GlobalPropertyDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalPropertyDependencyVtable {
            is_valid: GlobalPropertyDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: GlobalPropertyDependency::install,
            hash: GlobalPropertyDependency::hash,
            equals: GlobalPropertyDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellDependency {
    pub base: CompilationDependency,
    pub slot: ContextCellRef,
    pub state: ContextCellState,
}

impl ContextCellDependency {
    #[inline]
    pub unsafe fn new(slot: ContextCellRef, state: ContextCellState) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::ContextCell), slot, state };
        this.base.vptr = rt::table!(CONTEXT_CELL_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        ContextCellRef::state(&raw const (*this).slot) == (*this).state
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<ContextCell>(ContextCellRef::object(&raw const (*this).slot)),
            DependentCode::CONTEXT_CELL_CHANGED_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_7::<usize, ContextCellState, usize>(h.call((*this).slot.base.base), &raw const (*this).state)
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_context_cell(that);
        ObjectRef::equals(&raw const (*this).slot.base.base, (*zat).slot.base.base) && (*this).state == (*zat).state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellDependencyVtable {
    pub is_valid: unsafe fn(*const ContextCellDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const ContextCellDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const ContextCellDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const ContextCellDependency) -> usize,
    pub equals: unsafe fn(*const ContextCellDependency, *const CompilationDependency) -> bool,
}

pub static CONTEXT_CELL_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<ContextCellDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextCellDependencyVtable {
            is_valid: ContextCellDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: ContextCellDependency::install,
            hash: ContextCellDependency::hash,
            equals: ContextCellDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyContextExtensionDependency {
    pub base: CompilationDependency,
    pub scope_info: ScopeInfoRef,
}

impl EmptyContextExtensionDependency {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoRef) -> Self {
        let mut this =
            Self { base: CompilationDependency::new(CompilationDependencyKind::EmptyContextExtension), scope_info };
        this.base.vptr = rt::table!(EMPTY_CONTEXT_EXTENSION_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !ScopeInfoRef::some_context_has_extension(&raw const (*this).scope_info)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<ScopeInfo>(ScopeInfoRef::object(&raw const (*this).scope_info)),
            DependentCode::EMPTY_CONTEXT_EXTENSION_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2::<usize, usize>(h.call((*this).scope_info.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_empty_context_extension(that);
        ObjectRef::equals(&raw const (*this).scope_info.base.base, (*zat).scope_info.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyContextExtensionDependencyVtable {
    pub is_valid: unsafe fn(*const EmptyContextExtensionDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const EmptyContextExtensionDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const EmptyContextExtensionDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const EmptyContextExtensionDependency) -> usize,
    pub equals: unsafe fn(*const EmptyContextExtensionDependency, *const CompilationDependency) -> bool,
}

pub static EMPTY_CONTEXT_EXTENSION_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<EmptyContextExtensionDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyContextExtensionDependencyVtable {
            is_valid: EmptyContextExtensionDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: EmptyContextExtensionDependency::install,
            hash: EmptyContextExtensionDependency::hash,
            equals: EmptyContextExtensionDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectorDependency {
    pub base: CompilationDependency,
    pub cell: PropertyCellRef,
}

impl ProtectorDependency {
    #[inline]
    pub unsafe fn new(cell: PropertyCellRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::Protector), cell };
        this.base.vptr = rt::table!(PROTECTOR_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let cell = DirectHandle::<PropertyCell>::from_handle(PropertyCellRef::object(&raw const (*this).cell));
        PropertyCell::value(cell.arrow().arrow().arrow()).base.eq(Smi::from_int(Protectors::PROTECTOR_VALID).base)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<PropertyCell>(PropertyCellRef::object(&raw const (*this).cell)),
            DependentCode::PROPERTY_CELL_CHANGED_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2::<usize, usize>(h.call((*this).cell.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_protector(that);
        ObjectRef::equals(&raw const (*this).cell.base.base, (*zat).cell.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectorDependencyVtable {
    pub is_valid: unsafe fn(*const ProtectorDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const ProtectorDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const ProtectorDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const ProtectorDependency) -> usize,
    pub equals: unsafe fn(*const ProtectorDependency, *const CompilationDependency) -> bool,
}

pub static PROTECTOR_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<ProtectorDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtectorDependencyVtable {
            is_valid: ProtectorDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: ProtectorDependency::install,
            hash: ProtectorDependency::hash,
            equals: ProtectorDependency::equals,
        },
    },));

/// Check that an object slot will not change during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSlotValueDependency {
    pub base: CompilationDependency,
    pub object: Handle<HeapObject>,
    pub offset: i32,
    pub value: Handle<Object>,
}

impl ObjectSlotValueDependency {
    #[inline]
    pub unsafe fn new(object: HeapObjectRef, offset: i32, value: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::ObjectSlotValue),
            object: HeapObjectRef::object(&raw const object),
            offset,
            value: ObjectRef::object(&raw const value),
        };
        this.base.vptr = rt::table!(OBJECT_SLOT_VALUE_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let current_value: TaggedObject = if (*this).offset as usize == offset_of!(HeapObject, map) {
            TaggedObject::from_tagged_impl(HeapObject::map((*this).object.arrow_heap_object().arrow()).base.base)
        } else {
            <TaggedField<Object>>::relaxed_load::<TaggedObject>((*this).object.deref_heap_object(), (*this).offset)
        };
        (*this).value.deref_object().base.eq(current_value.base)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        hash_combine_i32::<usize, usize>(
            (*this).object.base.address(),
            &raw const (*this).offset,
            &(*this).value.base.address(),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_object_slot_value(that);
        HeapObject::address((*this).object.arrow_heap_object().arrow())
            == HeapObject::address((*zat).object.arrow_heap_object().arrow())
            && (*this).offset == (*zat).offset
            && (*this).value.base.address() == (*zat).value.base.address()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSlotValueDependencyVtable {
    pub is_valid: unsafe fn(*const ObjectSlotValueDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const ObjectSlotValueDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const ObjectSlotValueDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const ObjectSlotValueDependency) -> usize,
    pub equals: unsafe fn(*const ObjectSlotValueDependency, *const CompilationDependency) -> bool,
}

pub static OBJECT_SLOT_VALUE_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<ObjectSlotValueDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectSlotValueDependencyVtable {
            is_valid: ObjectSlotValueDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: ObjectSlotValueDependency::install,
            hash: ObjectSlotValueDependency::hash,
            equals: ObjectSlotValueDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindDependency {
    pub base: CompilationDependency,
    pub site: AllocationSiteRef,
    pub kind: ElementsKind,
}

impl ElementsKindDependency {
    #[inline]
    pub unsafe fn new(site: AllocationSiteRef, kind: ElementsKind) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::ElementsKind), site, kind };
        this.base.vptr = rt::table!(ELEMENTS_KIND_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let site = DirectHandle::<AllocationSite>::from_handle(AllocationSiteRef::object(&raw const (*this).site));
        let kind: ElementsKind = if AllocationSite::points_to_literal(site.arrow().arrow().arrow()) {
            Map::elements_kind(
                HeapObject::map(
                    AllocationSite::boilerplate_with_tag(site.arrow().arrow().arrow(), ACQUIRE_LOAD).arrow()
                        as *const HeapObject,
                )
                .arrow(),
            )
        } else {
            AllocationSite::get_elements_kind(site.arrow().arrow().arrow())
        };
        (*this).kind == kind
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {
        PendingDependencies::register(
            deps,
            Handle::<UnionContextCell>::from_handle::<AllocationSite>(AllocationSiteRef::object(
                &raw const (*this).site,
            )),
            DependentCode::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_i32_2::<usize>(h.call((*this).site.base.base), &((*this).kind as i32))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_elements_kind(that);
        ObjectRef::equals(&raw const (*this).site.base.base, (*zat).site.base.base) && (*this).kind == (*zat).kind
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsKindDependencyVtable {
    pub is_valid: unsafe fn(*const ElementsKindDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const ElementsKindDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const ElementsKindDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const ElementsKindDependency) -> usize,
    pub equals: unsafe fn(*const ElementsKindDependency, *const CompilationDependency) -> bool,
}

pub static ELEMENTS_KIND_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<ElementsKindDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsKindDependencyVtable {
            is_valid: ElementsKindDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: ElementsKindDependency::install,
            hash: ElementsKindDependency::hash,
            equals: ElementsKindDependency::equals,
        },
    },));

/// Only valid if the holder can use direct reads, since validation uses
/// get_own_constant_element_from_heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantElementDependency {
    pub base: CompilationDependency,
    pub holder: JSObjectRef,
    pub index: u32,
    pub element: ObjectRef,
}

impl OwnConstantElementDependency {
    #[inline]
    pub unsafe fn new(holder: JSObjectRef, index: u32, element: ObjectRef) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::OwnConstantElement),
            holder,
            index,
            element,
        };
        this.base.vptr = rt::table!(OWN_CONSTANT_ELEMENT_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let holder = JSObjectRef::object(&raw const (*this).holder).deref();
        let mut maybe_element = JSObjectRef::get_own_constant_element_from_heap(
            &raw const (*this).holder,
            broker,
            JSObject::elements(holder.arrow()),
            JSObject::get_elements_kind(holder.arrow()),
            (*this).index,
        );
        if !maybe_element.base.base.base.base.base.has_value() {
            return false;
        }
        let object = &raw const (*optional::<TaggedObject>::value_mut(&raw mut maybe_element)).base;
        let a = ObjectRef::object(&raw const (*this).element).deref_object().base;
        (*object).eq(a)
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_5::<usize, u32, usize>(
            h.call((*this).holder.base.base.base),
            &raw const (*this).index,
            &h.call((*this).element),
        )
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_own_constant_element(that);
        ObjectRef::equals(&raw const (*this).holder.base.base.base, (*zat).holder.base.base.base)
            && (*this).index == (*zat).index
            && ObjectRef::equals(&raw const (*this).element, (*zat).element)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnConstantElementDependencyVtable {
    pub is_valid: unsafe fn(*const OwnConstantElementDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const OwnConstantElementDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const OwnConstantElementDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const OwnConstantElementDependency) -> usize,
    pub equals: unsafe fn(*const OwnConstantElementDependency, *const CompilationDependency) -> bool,
}

pub static OWN_CONSTANT_ELEMENT_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<OwnConstantElementDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OwnConstantElementDependencyVtable {
            is_valid: OwnConstantElementDependency::is_valid,
            prepare_install: |p0, p1| unsafe {
                CompilationDependency::prepare_install(p0 as *const CompilationDependency, p1)
            },
            install: OwnConstantElementDependency::install,
            hash: OwnConstantElementDependency::hash,
            equals: OwnConstantElementDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoSlackTrackingChangeDependency {
    pub base: CompilationDependency,
    pub map: MapRef,
}

impl NoSlackTrackingChangeDependency {
    #[inline]
    pub unsafe fn new(map: MapRef) -> Self {
        let mut this = Self { base: CompilationDependency::new(CompilationDependencyKind::NoSlackTrackingChange), map };
        this.base.vptr = rt::table!(NO_SLACK_TRACKING_CHANGE_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if MapRef::construction_counter(&raw const (*this).map) != 0
            && Map::construction_counter(MapRef::object(&raw const (*this).map).arrow().arrow()) == 0
        {
            // Slack tracking finished during compilation.
            return false;
        }
        MapRef::unused_property_fields(&raw const (*this).map)
            == Map::unused_property_fields(MapRef::object(&raw const (*this).map).arrow().arrow())
            && MapRef::get_in_object_properties(&raw const (*this).map)
                == Map::get_in_object_properties(MapRef::object(&raw const (*this).map).arrow().arrow())
    }

    #[inline]
    pub unsafe fn prepare_install(this: *const Self, p1: *mut JSHeapBroker) {}

    #[inline]
    pub unsafe fn install(this: *const Self, p1: *mut JSHeapBroker, p2: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_2::<usize, usize>(h.call((*this).map.base.base))
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_no_slack_tracking_change(that);
        ObjectRef::equals(&raw const (*this).map.base.base, (*zat).map.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoSlackTrackingChangeDependencyVtable {
    pub is_valid: unsafe fn(*const NoSlackTrackingChangeDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const NoSlackTrackingChangeDependency, *mut JSHeapBroker),
    pub install: unsafe fn(*const NoSlackTrackingChangeDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const NoSlackTrackingChangeDependency) -> usize,
    pub equals: unsafe fn(*const NoSlackTrackingChangeDependency, *const CompilationDependency) -> bool,
}

pub static NO_SLACK_TRACKING_CHANGE_DEPENDENCY_VTABLE: rt::Const<(rt::VTable<NoSlackTrackingChangeDependencyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NoSlackTrackingChangeDependencyVtable {
            is_valid: NoSlackTrackingChangeDependency::is_valid,
            prepare_install: NoSlackTrackingChangeDependency::prepare_install,
            install: NoSlackTrackingChangeDependency::install,
            hash: NoSlackTrackingChangeDependency::hash,
            equals: NoSlackTrackingChangeDependency::equals,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapInstanceSizePredictionDependency {
    pub base: CompilationDependency,
    pub function: JSFunctionRef,
    pub instance_size: i32,
}

impl InitialMapInstanceSizePredictionDependency {
    #[inline]
    pub unsafe fn new(function: JSFunctionRef, instance_size: i32) -> Self {
        let mut this = Self {
            base: CompilationDependency::new(CompilationDependencyKind::InitialMapInstanceSizePrediction),
            function,
            instance_size,
        };
        this.base.vptr = rt::table!(INITIAL_MAP_INSTANCE_SIZE_PREDICTION_DEPENDENCY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        // The dependency is valid if the prediction is the same as the current
        // slack tracking result.
        if !JSFunction::has_initial_map(JSFunctionRef::object(&raw const (*this).function).arrow().arrow()) {
            return false;
        }
        let instance_size = JSFunction::compute_instance_size_with_min_slack(
            JSFunctionRef::object(&raw const (*this).function).arrow().arrow(),
            JSHeapBroker::isolate(broker),
        );
        instance_size == (*this).instance_size
    }

    #[inline]
    pub unsafe fn prepare_install(this: *const Self, broker: *mut JSHeapBroker) {
        JSFunction::complete_inobject_slack_tracking_if_active(
            JSFunctionRef::object(&raw const (*this).function).arrow().arrow(),
            JSHeapBroker::isolate(broker),
        );
    }

    #[inline]
    pub unsafe fn install(this: *const Self, broker: *mut JSHeapBroker, deps: *mut PendingDependencies) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        let h = rt::room!(ObjectRefHash);
        hash_combine_i32_2::<usize>(h.call((*this).function.base.base.base.base), &raw const (*this).instance_size)
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const CompilationDependency) -> bool {
        let zat = CompilationDependency::as_initial_map_instance_size_prediction(that);
        ObjectRef::equals(&raw const (*this).function.base.base.base.base, (*zat).function.base.base.base.base)
            && (*this).instance_size == (*zat).instance_size
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialMapInstanceSizePredictionDependencyVtable {
    pub is_valid: unsafe fn(*const InitialMapInstanceSizePredictionDependency, *mut JSHeapBroker) -> bool,
    pub prepare_install: unsafe fn(*const InitialMapInstanceSizePredictionDependency, *mut JSHeapBroker),
    pub install:
        unsafe fn(*const InitialMapInstanceSizePredictionDependency, *mut JSHeapBroker, *mut PendingDependencies),
    pub hash: unsafe fn(*const InitialMapInstanceSizePredictionDependency) -> usize,
    pub equals: unsafe fn(*const InitialMapInstanceSizePredictionDependency, *const CompilationDependency) -> bool,
}

pub static INITIAL_MAP_INSTANCE_SIZE_PREDICTION_DEPENDENCY_VTABLE: rt::Const<(
    rt::VTable<InitialMapInstanceSizePredictionDependencyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InitialMapInstanceSizePredictionDependencyVtable {
        is_valid: InitialMapInstanceSizePredictionDependency::is_valid,
        prepare_install: InitialMapInstanceSizePredictionDependency::prepare_install,
        install: InitialMapInstanceSizePredictionDependency::install,
        hash: InitialMapInstanceSizePredictionDependency::hash,
        equals: InitialMapInstanceSizePredictionDependency::equals,
    },
},));

impl CompilationDependencies {
    /// Records {dependency} if not null.
    pub unsafe fn record_dependency(this: *mut Self, dependency: *const CompilationDependency) {
        if !dependency.is_null() {
            UnorderedSetCompilationDependencyEqual::insert_copy(
                &raw mut (*this).dependencies.base,
                &raw const dependency,
            );
        }
    }

    /// Return the initial map of {function} and record the assumption that it
    /// stays the initial map.
    pub unsafe fn depend_on_initial_map(this: *mut Self, function: JSFunctionRef) -> MapRef {
        let map = JSFunctionRef::initial_map(&raw const function, (*this).broker);
        Self::record_dependency(
            this,
            Zone::make::<InitialMapDependency>((*this).zone, InitialMapDependency::new((*this).broker, function, map))
                as *const CompilationDependency,
        );
        map
    }

    /// Return the "prototype" property of the given function and record the
    /// assumption that it doesn't change.
    pub unsafe fn depend_on_prototype_property(this: *mut Self, function: JSFunctionRef) -> HeapObjectRef {
        let prototype = JSFunctionRef::instance_prototype(&raw const function, (*this).broker);
        Self::record_dependency(
            this,
            Zone::make::<PrototypePropertyDependency>(
                (*this).zone,
                PrototypePropertyDependency::new((*this).broker, function, prototype.base),
            ) as *const CompilationDependency,
        );
        prototype
    }

    /// Record the assumption that {map} stays stable.
    pub unsafe fn depend_on_stable_map(this: *mut Self, map: MapRef) {
        if MapRef::can_transition(&raw const map) {
            Self::record_dependency(
                this,
                Zone::make::<StableMapDependency>((*this).zone, StableMapDependency::new(map))
                    as *const CompilationDependency,
            );
        }
    }

    /// Depend on the fact that accessing property |property_name| from
    /// |receiver_map| yields the constant value |constant|, which is held by
    /// |holder|. Therefore, must be invalidated if |property_name| is added to any
    /// of the objects between receiver and |holder| on the prototype chain, b) any
    /// of the objects on the prototype chain up to |holder| change prototypes, or
    /// c) the value of |property_name| in |holder| changes.
    /// If PropertyKind is Data, |constant| is the value of the property in
    /// question. In case of PropertyKind::Accessor, |constant| is the accessor
    /// function (i.e., getter or setter) itself, not the overall AccessorPair.
    pub unsafe fn depend_on_constant_in_dictionary_prototype_chain(
        this: *mut Self,
        receiver_map: MapRef,
        property_name: NameRef,
        constant: ObjectRef,
        kind: PropertyKind,
    ) {
        Self::record_dependency(
            this,
            Zone::make::<ConstantInDictionaryPrototypeChainDependency>(
                (*this).zone,
                ConstantInDictionaryPrototypeChainDependency::new(receiver_map, property_name, constant, kind),
            ) as *const CompilationDependency,
        );
    }

    /// Return a field's constness and, if kConst, record the assumption that it
    /// remains kConst. The field is identified by the arguments.
    ///
    /// For arrays, arguments objects and value wrappers, only consider the field
    /// kConst if the map is stable (and register stability dependency in that
    /// case).  This is to ensure that fast elements kind transitions cannot be
    /// used to mutate fields without deoptimization of the dependent code.
    pub unsafe fn depend_on_field_constness(
        this: *mut Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
    ) -> PropertyConstness {
        let constness = MapRef::get_property_details(&raw const map, (*this).broker, descriptor).constness();
        if matches!(constness, PropertyConstness::Mutable) {
            return constness;
        }
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::can_have_fast_transitionable_elements_kind_with_instance_type(MapRef::instance_type(&raw const map)) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !MapRef::is_stable(&raw const map) {
                return PropertyConstness::Mutable;
            }
            Self::depend_on_stable_map(this, map);
        }
        Self::record_dependency(
            this,
            Zone::make::<FieldConstnessDependency>((*this).zone, FieldConstnessDependency::new(map, owner, descriptor))
                as *const CompilationDependency,
        );
        PropertyConstness::Const
    }

    pub unsafe fn field_constness_dependency_off_the_record(
        this: *mut Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
    ) -> optional<*const CompilationDependency> {
        // If the map can have fast elements transitions, then the field can be only
        // considered constant if the map does not transition.
        if Map::can_have_fast_transitionable_elements_kind_with_instance_type(MapRef::instance_type(&raw const map)) {
            // If the map can already transition away, let us report the field as
            // mutable.
            if !MapRef::is_stable(&raw const map) {
                return optional::<*const CompilationDependency>::new_2();
            }
            Self::depend_on_stable_map(this, map);
        }
        optional::<*const CompilationDependency>::from_v_field_constness_dependency(Zone::make::<
            FieldConstnessDependency,
        >(
            (*this).zone,
            FieldConstnessDependency::new(map, owner, descriptor),
        ))
    }

    /// Record the assumption that neither {cell}'s {CellType} changes, nor the
    /// {is_read_only()} flag of {cell}'s {PropertyDetails}.
    pub unsafe fn depend_on_global_property(this: *mut Self, cell: PropertyCellRef) {
        let type_ = PropertyCellRef::property_details(&raw const cell).cell_type();
        let read_only = PropertyCellRef::property_details(&raw const cell).is_read_only();
        // Read the map through the broker so validation checks the same map the
        // compiler used.
        let mut value_map = OptionalMapRef::new();
        if matches!(type_, PropertyCellType::ConstantType) {
            let value = PropertyCellRef::value(&raw const cell, (*this).broker);
            if ObjectRef::is_heap_object(&raw const value) {
                value_map = OptionalMapRef::from_ref_map_ref(HeapObjectRef::map(
                    &ObjectRef::as_heap_object(&raw const value),
                    (*this).broker,
                ));
            }
        }
        Self::record_dependency(
            this,
            Zone::make::<GlobalPropertyDependency>(
                (*this).zone,
                GlobalPropertyDependency::new(cell, type_, read_only, value_map),
            ) as *const CompilationDependency,
        );
    }

    /// Record a property assumption in the script context slot.
    pub unsafe fn depend_on_context_cell_context_ref(
        this: *mut Self,
        script_context: ContextRef,
        index: usize,
        state: ContextCellState,
        broker: *mut JSHeapBroker,
    ) -> bool {
        if !Context::has_context_cells(ContextRef::object(&raw const script_context).arrow().arrow()) {
            return false;
        }
        let value = ContextRef::get(&raw const script_context, broker, index as i32);
        if !value.to_bool()
            || !ObjectRef::is_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(&mut value.arrow_object_ref()))
        {
            return false;
        }
        let slot = ObjectRef::as_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(&mut value.arrow_object_ref()));
        Self::record_dependency(
            this,
            Zone::make::<ContextCellDependency>((*this).zone, ContextCellDependency::new(slot, state))
                as *const CompilationDependency,
        );
        true
    }

    pub unsafe fn depend_on_context_cell(this: *mut Self, slot: ContextCellRef, state: ContextCellState) -> bool {
        Self::record_dependency(
            this,
            Zone::make::<ContextCellDependency>((*this).zone, ContextCellDependency::new(slot, state))
                as *const CompilationDependency,
        );
        true
    }

    /// Record the assumption that respective contexts do not have context
    /// extension, if true.
    pub unsafe fn depend_on_empty_context_extension(this: *mut Self, scope_info: ScopeInfoRef) -> bool {
        if !V8_FLAGS.empty_context_extension_dep.to_bool() {
            return false;
        }
        if HeapLayout::in_read_only_space(ScopeInfoRef::object(&raw const scope_info).deref().base)
            || ScopeInfo::some_context_has_extension(ScopeInfoRef::object(&raw const scope_info).arrow().arrow())
        {
            // There are respective contexts with non-empty context extension, so
            // dynamic checks are required.
            return false;
        }
        Self::record_dependency(
            this,
            Zone::make::<EmptyContextExtensionDependency>(
                (*this).zone,
                EmptyContextExtensionDependency::new(scope_info),
            ) as *const CompilationDependency,
        );
        true
    }

    /// Return the validity of the given protector and, if true, record the
    /// assumption that the protector remains valid.
    pub unsafe fn depend_on_protector(this: *mut Self, cell: PropertyCellRef) -> bool {
        PropertyCellRef::cache_as_protector(&raw const cell, (*this).broker);
        if ObjectRef::as_smi(&PropertyCellRef::value(&raw const cell, (*this).broker)) != Protectors::PROTECTOR_VALID {
            return false;
        }
        Self::record_dependency(
            this,
            Zone::make::<ProtectorDependency>((*this).zone, ProtectorDependency::new(cell))
                as *const CompilationDependency,
        );
        true
    }

    pub unsafe fn depend_on_mega_dom_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::mega_dom_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_no_profiling_protector(this: *mut Self) -> bool {
        if Isolate::is_profiling(JSHeapBroker::isolate((*this).broker)) {
            return false;
        }
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::no_profiling_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_no_undetectable_objects_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::no_undetectable_objects_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    /// Convenience wrappers around {depend_on_protector}.
    pub unsafe fn depend_on_array_buffer_detaching_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::array_buffer_detaching_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_array_buffer_mutable_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::array_buffer_mutable_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_array_iterator_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::array_iterator_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_array_species_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::array_species_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_no_elements_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::no_elements_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_no_date_time_configuration_change_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::no_date_time_configuration_change_protector(Isolate::factory(JSHeapBroker::isolate(
                    (*this).broker,
                ))),
            ),
        )
    }

    pub unsafe fn depend_on_promise_hook_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::promise_hook_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_promise_species_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::promise_species_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_promise_then_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::promise_then_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    pub unsafe fn depend_on_string_wrapper_to_primitive_protector(this: *mut Self) -> bool {
        Self::depend_on_protector(
            this,
            make_ref_handle::<PropertyCell, PropertyCellRef>(
                (*this).broker,
                Factory::string_wrapper_to_primitive_protector(Isolate::factory(JSHeapBroker::isolate((*this).broker))),
            ),
        )
    }

    /// Record the assumption that {site}'s {ElementsKind} doesn't change.
    pub unsafe fn depend_on_elements_kind(this: *mut Self, site: AllocationSiteRef) {
        let kind: ElementsKind = if AllocationSiteRef::points_to_literal(&raw const site) {
            MapRef::elements_kind(&HeapObjectRef::map(
                &mut AllocationSiteRef::boilerplate(&raw const site, (*this).broker).value() as *mut JSObjectRef
                    as *const HeapObjectRef,
                (*this).broker,
            ))
        } else {
            AllocationSiteRef::get_elements_kind(&raw const site)
        };
        if AllocationSite::should_track(kind) {
            Self::record_dependency(
                this,
                Zone::make::<ElementsKindDependency>((*this).zone, ElementsKindDependency::new(site, kind))
                    as *const CompilationDependency,
            );
        }
    }

    /// Check that an object slot will not change during compilation.
    pub unsafe fn depend_on_object_slot_value(this: *mut Self, object: HeapObjectRef, offset: i32, value: ObjectRef) {
        Self::record_dependency(
            this,
            Zone::make::<ObjectSlotValueDependency>((*this).zone, ObjectSlotValueDependency::new(object, offset, value))
                as *const CompilationDependency,
        );
    }

    pub unsafe fn depend_on_own_constant_element(this: *mut Self, holder: JSObjectRef, index: u32, element: ObjectRef) {
        Self::record_dependency(
            this,
            Zone::make::<OwnConstantElementDependency>(
                (*this).zone,
                OwnConstantElementDependency::new(holder, index, element),
            ) as *const CompilationDependency,
        );
    }

    /// Record the assumption that the {value} read from {holder} at {index} on the
    /// background thread is the correct value for a given property.
    pub unsafe fn depend_on_own_constant_data_property(
        this: *mut Self,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: ObjectRef,
    ) {
        Self::record_dependency(
            this,
            Zone::make::<OwnConstantDataPropertyDependency>(
                (*this).zone,
                OwnConstantDataPropertyDependency::new((*this).broker, holder, map, index, value),
            ) as *const CompilationDependency,
        );
    }

    pub unsafe fn depend_on_own_constant_double_property(
        this: *mut Self,
        holder: JSObjectRef,
        map: MapRef,
        index: FieldIndex,
        value: Float64,
    ) {
        Self::record_dependency(
            this,
            Zone::make::<OwnConstantDoublePropertyDependency>(
                (*this).zone,
                OwnConstantDoublePropertyDependency::new((*this).broker, holder, map, index, value),
            ) as *const CompilationDependency,
        );
    }

    /// Record the assumption that the {value} read from {holder} at {index} on the
    /// background thread is the correct value for a given dictionary property.
    pub unsafe fn depend_on_own_constant_dictionary_property(
        this: *mut Self,
        holder: JSObjectRef,
        index: InternalIndex,
        value: ObjectRef,
    ) {
        Self::record_dependency(
            this,
            Zone::make::<OwnConstantDictionaryPropertyDependency>(
                (*this).zone,
                OwnConstantDictionaryPropertyDependency::new((*this).broker, holder, index, value),
            ) as *const CompilationDependency,
        );
    }
}

#[inline(always)]
pub unsafe fn trace_invalid_compilation_dependency(broker: *mut JSHeapBroker, d: *const CompilationDependency) {
    print_f(
        c"Compilation aborted due to invalid dependency: %s\n".as_ptr(),
        rt::va!(CompilationDependency::to_string(d)),
    );
}

impl CompilationDependencies {
    pub unsafe fn commit(this: *mut Self, code: Handle<Code>) -> bool {
        if !Self::prepare_install(this) {
            return false;
        }
        {
            rt::local!(pending_deps = PendingDependencies::construct((*this).zone));
            let mut begin = UnorderedSetCompilationDependencyEqual::begin_mut(&raw mut (*this).dependencies.base);
            let end = UnorderedSetCompilationDependencyEqual::end_mut(&raw mut (*this).dependencies.base);
            while ne_hash_const_iterator::<*const CompilationDependency, *const CompilationDependency>(begin, end) {
                let dep = *begin.deref();
                // Check each dependency's validity again right before installing it,
                // because the first iteration above might have invalidated some
                // dependencies. For example, PrototypePropertyDependency::prepare_install
                // can call ensure_has_initial_map, which can invalidate a
                // StableMapDependency on the prototype object's map.
                if !CompilationDependency::is_valid(dep, (*this).broker) {
                    if V8_FLAGS.trace_compilation_dependencies.to_bool() {
                        trace_invalid_compilation_dependency((*this).broker, dep);
                    }
                    UnorderedSetCompilationDependencyEqual::clear(&raw mut (*this).dependencies.base);
                    return false;
                }
                CompilationDependency::install(dep, (*this).broker, pending_deps);
                __hash_const_iterator::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::inc(&raw mut begin);
            }
            PendingDependencies::install_all(pending_deps, JSHeapBroker::isolate((*this).broker), code);
        }
        // It is even possible that a GC during the above installations invalidated
        // one of the dependencies. However, this should only affect function
        // consistency dependencies, which we assert below. It is safe to return
        // successfully in this case, because since the function state was deemed
        // consistent above, that means the compilation saw a self-consistent state
        // of the jsfunction.
        if V8_FLAGS.stress_gc_during_compilation.to_bool() {
            Heap::precise_collect_all_garbage(
                Isolate::heap_mut(JSHeapBroker::isolate((*this).broker)),
                GCFlags::from_flag_gc_flag(GCFlag::Forced),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
            );
        }
        UnorderedSetCompilationDependencyEqual::clear(&raw mut (*this).dependencies.base);
        true
    }

    pub unsafe fn prepare_install(this: *mut Self) -> bool {
        if V8_FLAGS.predictable.to_bool() {
            return Self::prepare_install_predictable(this);
        }
        let mut begin = UnorderedSetCompilationDependencyEqual::begin_mut(&raw mut (*this).dependencies.base);
        let end = UnorderedSetCompilationDependencyEqual::end_mut(&raw mut (*this).dependencies.base);
        while ne_hash_const_iterator::<*const CompilationDependency, *const CompilationDependency>(begin, end) {
            let dep = *begin.deref();
            if !CompilationDependency::is_valid(dep, (*this).broker) {
                if V8_FLAGS.trace_compilation_dependencies.to_bool() {
                    trace_invalid_compilation_dependency((*this).broker, dep);
                }
                UnorderedSetCompilationDependencyEqual::clear(&raw mut (*this).dependencies.base);
                return false;
            }
            CompilationDependency::dyn_prepare_install(dep, (*this).broker);
            __hash_const_iterator::<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>::inc(
                &raw mut begin,
            );
        }
        true
    }

    pub unsafe fn prepare_install_predictable(this: *mut Self) -> bool {
        check_3!(V8_FLAGS.predictable, c"v8_flags.predictable");
        rt::scoped!(
            vector<*const CompilationDependency, allocator<*const CompilationDependency>>,
            deps = vector::<*const CompilationDependency, allocator<*const CompilationDependency>>::with_first_first_4::<
                __hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
                *mut __hash_node<*const CompilationDependency, *const CompilationDependency>,
            >(
                UnorderedSetCompilationDependencyEqual::begin_mut(&raw mut (*this).dependencies.base),
                UnorderedSetCompilationDependencyEqual::end_mut(&raw mut (*this).dependencies.base)
            )
        );
        sort::<
            __wrap_iter<*mut *const CompilationDependency>,
            *mut *const CompilationDependency,
            __unwrap_iter_impl<__wrap_iter<*mut *const CompilationDependency>>,
        >(
            vector::<*const CompilationDependency, allocator<*const CompilationDependency>>::begin_mut(&raw mut deps),
            vector::<*const CompilationDependency, allocator<*const CompilationDependency>>::end_mut(&raw mut deps),
        );
        for dep in rt::values(
            vector::<*const CompilationDependency, allocator<*const CompilationDependency>>::begin_mut(&raw mut deps)
                .__i,
            vector::<*const CompilationDependency, allocator<*const CompilationDependency>>::end_mut(&raw mut deps).__i,
        ) {
            if !CompilationDependency::is_valid(dep, (*this).broker) {
                if V8_FLAGS.trace_compilation_dependencies.to_bool() {
                    trace_invalid_compilation_dependency((*this).broker, dep);
                }
                UnorderedSetCompilationDependencyEqual::clear(&raw mut (*this).dependencies.base);
                return false;
            }
            CompilationDependency::dyn_prepare_install(dep, (*this).broker);
        }
        true
    }
}

impl CompilationDependency {
    pub unsafe fn as_consistent_js_function_view(this: *const Self) -> *const ConsistentJSFunctionViewDependency {
        this as *const ConsistentJSFunctionViewDependency
    }

    pub unsafe fn as_constant_in_dictionary_prototype_chain(
        this: *const Self,
    ) -> *const ConstantInDictionaryPrototypeChainDependency {
        this as *const ConstantInDictionaryPrototypeChainDependency
    }

    pub unsafe fn as_context_cell(this: *const Self) -> *const ContextCellDependency {
        this as *const ContextCellDependency
    }

    pub unsafe fn as_elements_kind(this: *const Self) -> *const ElementsKindDependency {
        this as *const ElementsKindDependency
    }

    pub unsafe fn as_empty_context_extension(this: *const Self) -> *const EmptyContextExtensionDependency {
        this as *const EmptyContextExtensionDependency
    }

    pub unsafe fn as_field_constness(this: *const Self) -> *const FieldConstnessDependency {
        this as *const FieldConstnessDependency
    }

    pub unsafe fn as_field_representation(this: *const Self) -> *const FieldRepresentationDependency {
        this as *const FieldRepresentationDependency
    }

    pub unsafe fn as_field_type(this: *const Self) -> *const FieldTypeDependency { this as *const FieldTypeDependency }

    pub unsafe fn as_global_property(this: *const Self) -> *const GlobalPropertyDependency {
        this as *const GlobalPropertyDependency
    }

    pub unsafe fn as_initial_map(this: *const Self) -> *const InitialMapDependency {
        this as *const InitialMapDependency
    }

    pub unsafe fn as_initial_map_instance_size_prediction(
        this: *const Self,
    ) -> *const InitialMapInstanceSizePredictionDependency {
        this as *const InitialMapInstanceSizePredictionDependency
    }

    pub unsafe fn as_no_slack_tracking_change(this: *const Self) -> *const NoSlackTrackingChangeDependency {
        this as *const NoSlackTrackingChangeDependency
    }

    pub unsafe fn as_object_slot_value(this: *const Self) -> *const ObjectSlotValueDependency {
        this as *const ObjectSlotValueDependency
    }

    pub unsafe fn as_own_constant_data_property(this: *const Self) -> *const OwnConstantDataPropertyDependency {
        this as *const OwnConstantDataPropertyDependency
    }

    pub unsafe fn as_own_constant_dictionary_property(
        this: *const Self,
    ) -> *const OwnConstantDictionaryPropertyDependency {
        this as *const OwnConstantDictionaryPropertyDependency
    }

    pub unsafe fn as_own_constant_double_property(this: *const Self) -> *const OwnConstantDoublePropertyDependency {
        this as *const OwnConstantDoublePropertyDependency
    }

    pub unsafe fn as_own_constant_element(this: *const Self) -> *const OwnConstantElementDependency {
        this as *const OwnConstantElementDependency
    }

    pub unsafe fn as_protector(this: *const Self) -> *const ProtectorDependency { this as *const ProtectorDependency }

    pub unsafe fn as_prototype_property(this: *const Self) -> *const PrototypePropertyDependency {
        this as *const PrototypePropertyDependency
    }

    pub unsafe fn as_stable_map(this: *const Self) -> *const StableMapDependency { this as *const StableMapDependency }

    pub unsafe fn as_transition(this: *const Self) -> *const TransitionDependency {
        this as *const TransitionDependency
    }
}

impl CompilationDependencies {
    /// For each given map, depend on the stability of (the maps of) all prototypes
    /// up to (and including) the {last_prototype}.
    pub unsafe fn depend_on_stable_prototype_chains(
        this: *mut Self,
        receiver_maps: *const ZoneVector<MapRef>,
        start: WhereToStart,
        last_prototype: OptionalJSObjectRef,
    ) {
        for receiver_map in
            rt::values(ZoneVector::<MapRef>::begin(receiver_maps), ZoneVector::<MapRef>::end(receiver_maps))
        {
            Self::depend_on_stable_prototype_chain(this, receiver_map, start, last_prototype);
        }
    }

    /// For the given map, depend on the stability of (the maps of) all prototypes
    /// up to (and including) the {last_prototype}.
    pub unsafe fn depend_on_stable_prototype_chain(
        this: *mut Self,
        mut receiver_map: MapRef,
        start: WhereToStart,
        last_prototype: OptionalJSObjectRef,
    ) {
        if MapRef::is_primitive_map(&raw const receiver_map) {
            // Perform the implicit ToObject for primitives here.
            // Implemented according to ES6 section 7.3.2 GetV (V, P).
            // Note: Keep sync'd with AccessInfoFactory::compute_property_access_info.
            let constructor = NativeContextRef::get_constructor_function(
                &JSHeapBroker::target_native_context((*this).broker),
                (*this).broker,
                receiver_map,
            );
            receiver_map = JSFunctionRef::initial_map(&constructor.value(), (*this).broker);
        }
        if matches!(start, WhereToStart::StartAtReceiver) {
            Self::depend_on_stable_map(this, receiver_map);
        }
        let mut map = receiver_map;
        loop {
            let proto = MapRef::prototype(&raw const map, (*this).broker);
            if !ObjectRef::is_js_object(&raw const proto.base) {
                let _cmp = cmp_eq_impl_oddball_type(
                    MapRef::oddball_type(&HeapObjectRef::map(&raw const proto, (*this).broker), (*this).broker),
                    OddballType::Null,
                );
                rt::check!(_cmp, v8_fatal, c"proto.map(broker_).oddball_type(broker_) == OddballType::kNull");
                break;
            }
            map = HeapObjectRef::map(&raw const proto, (*this).broker);
            Self::depend_on_stable_map(this, map);
            if last_prototype.has_value()
                && ObjectRef::equals(&raw const proto.base, last_prototype.deref().base.base.base)
            {
                break;
            }
        }
    }

    /// Like depend_on_elements_kind but also applies to all nested allocation sites.
    pub unsafe fn depend_on_elements_kinds(this: *mut Self, site: AllocationSiteRef) {
        let mut current = site;
        loop {
            Self::depend_on_elements_kind(this, current);
            if !ObjectRef::is_allocation_site(&AllocationSiteRef::nested_site(&raw const current, (*this).broker)) {
                break;
            }
            current =
                ObjectRef::as_allocation_site(&AllocationSiteRef::nested_site(&raw const current, (*this).broker));
        }
        check_eq!(
            ObjectRef::as_smi(&AllocationSiteRef::nested_site(&raw const current, (*this).broker)),
            0,
            c"current.nested_site(broker_).AsSmi() == 0"
        );
    }

    pub unsafe fn depend_on_consistent_js_function_view(this: *mut Self, function: JSFunctionRef) {
        Self::record_dependency(
            this,
            Zone::make::<ConsistentJSFunctionViewDependency>(
                (*this).zone,
                ConsistentJSFunctionViewDependency::new(function),
            ) as *const CompilationDependency,
        );
    }

    /// Record the assumption that slack tracking for {map} doesn't change during
    /// compilation. This gives no guarantees about slack tracking changes after
    /// the compilation is finished (ie, it Validates the dependency, but doesn't
    /// Install anything).
    pub unsafe fn depend_on_no_slack_tracking_change(this: *mut Self, map: MapRef) {
        if MapRef::construction_counter(&raw const map) == 0 {
            return;
        }
        Self::record_dependency(
            this,
            Zone::make::<NoSlackTrackingChangeDependency>((*this).zone, NoSlackTrackingChangeDependency::new(map))
                as *const CompilationDependency,
        );
    }
}

impl SlackTrackingPrediction {
    pub unsafe fn construct(this: *mut Self, initial_map: MapRef, instance_size: i32) {
        (*this).instance_size = instance_size;
        (*this).inobject_property_count = (instance_size >> TAGGED_SIZE_LOG2)
            - MapRef::get_in_object_properties_start_in_words(&raw const initial_map) as i32;
    }
}

impl CompilationDependencies {
    /// Predict the final instance size for {function}'s initial map and record
    /// the assumption that this prediction is correct. In addition, register
    /// the initial map dependency. This method returns the {function}'s the
    /// predicted minimum slack instance size count (wrapped together with
    /// the corresponding in-object property count for convenience).
    pub unsafe fn depend_on_initial_map_instance_size_prediction(
        this: *mut Self,
        function: JSFunctionRef,
    ) -> SlackTrackingPrediction {
        let initial_map = Self::depend_on_initial_map(this, function);
        let instance_size =
            JSFunctionRef::initial_map_instance_size_with_min_slack(&raw const function, (*this).broker);
        // Currently, we always install the prediction dependency. If this turns out
        // to be too expensive, we can only install the dependency if slack
        // tracking is active.
        Self::record_dependency(
            this,
            Zone::make::<InitialMapInstanceSizePredictionDependency>(
                (*this).zone,
                InitialMapInstanceSizePredictionDependency::new(function, instance_size),
            ) as *const CompilationDependency,
        );
        check_le_2!(
            instance_size,
            MapRef::instance_size(&JSFunctionRef::initial_map(&raw const function, (*this).broker)),
            c"instance_size <= function.initial_map(broker_).instance_size()"
        );
        {
            rt::local!(v = SlackTrackingPrediction::construct(initial_map, instance_size));
            *v
        }
    }

    // The methods below allow for gathering dependencies without actually
    // recording them. They can be recorded at a later time via record_dependency
    // (or they can be ignored).

    /// Gather the assumption that {target_map} can be transitioned to, i.e., that
    /// it does not become deprecated.
    pub unsafe fn transition_dependency_off_the_record(
        this: *const Self,
        target_map: MapRef,
    ) -> *const CompilationDependency {
        if MapRef::can_be_deprecated(&raw const target_map) {
            Zone::make::<TransitionDependency>((*this).zone, TransitionDependency::new(target_map))
                as *const CompilationDependency
        } else {
            std::ptr::null::<CompilationDependency>()
        }
    }

    /// Gather the assumption that the field representation of a field does not
    /// change. The field is identified by the arguments.
    pub unsafe fn field_representation_dependency_off_the_record(
        this: *const Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        representation: Representation,
    ) -> *const CompilationDependency {
        Zone::make::<FieldRepresentationDependency>(
            (*this).zone,
            FieldRepresentationDependency::new(map, owner, descriptor, representation),
        ) as *const CompilationDependency
    }

    /// Gather the assumption that the field type of a field does not change. The
    /// field is identified by the arguments.
    pub unsafe fn field_type_dependency_off_the_record(
        this: *const Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        type_: ObjectRef,
    ) -> *const CompilationDependency {
        Zone::make::<FieldTypeDependency>((*this).zone, FieldTypeDependency::new(map, owner, descriptor, type_))
            as *const CompilationDependency
    }

    pub unsafe fn depend_on_field_representation(
        this: *mut Self,
        map: MapRef,
        owner: MapRef,
        descriptor: InternalIndex,
        representation: Representation,
    ) {
        Self::record_dependency(
            this,
            Zone::make::<FieldRepresentationDependency>(
                (*this).zone,
                FieldRepresentationDependency::new(map, owner, descriptor, representation),
            ) as *const CompilationDependency,
        );
    }
}
